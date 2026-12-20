//! Assemble OCI layouts from the single-platform USTAR archives emitted by AION.
use super::{
    Result, Stage, TARGETS, Target, fs, hash, invalid, io,
    oci::{CONFIG, INDEX, LAYER, MANIFEST},
};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    io::Read,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

const MAX_ARCHIVE: u64 = 64 * 1024 * 1024;
const BLOCK: usize = 512;
const LAYOUT: &str = r#"{"imageLayoutVersion":"1.0.0"}"#;
const BLOBS: &str = "blobs/sha256/";

type Files<'a> = BTreeMap<&'a str, &'a [u8]>;
type Blobs<'a> = [(&'a str, &'a [u8]); 3];
type Input<T> = std::result::Result<T, &'static str>;

fn octal(field: &[u8]) -> Option<usize> {
    usize::from_str_radix(
        std::str::from_utf8(field).ok()?.trim_matches([' ', '\0']),
        8,
    )
    .ok()
}

// AION writes short names, ordinary files and two optional directory entries.
// Inspect bounded slices in memory instead of extracting archive-controlled paths.
fn files(mut tar: &[u8]) -> Input<Files<'_>> {
    let error = "Invalid AION USTAR archive";
    let mut entries = BTreeMap::new();
    while let Some((header, rest)) = tar.split_at_checked(BLOCK) {
        if header.iter().all(|&byte| byte == 0) {
            return if rest.len() >= BLOCK
                && rest.len() % BLOCK == 0
                && rest.iter().all(|&byte| byte == 0)
            {
                Ok(entries)
            } else {
                Err(error)
            };
        }
        let checksum = header[..148]
            .iter()
            .chain(&header[156..])
            .map(|&byte| usize::from(byte))
            .sum::<usize>()
            + 8 * usize::from(b' ');
        if &header[257..265] != b"ustar\x0000"
            || header[345..500].iter().any(|&byte| byte != 0)
            || octal(&header[148..156]) != Some(checksum)
        {
            return Err(error);
        }
        let end = header[..100]
            .iter()
            .position(|&byte| byte == 0)
            .ok_or(error)?;
        let name = std::str::from_utf8(&header[..end]).map_err(|_| error)?;
        let size = octal(&header[124..136]).ok_or(error)?;
        let data = rest.get(..size).ok_or(error)?;
        tar = rest.get(size.next_multiple_of(BLOCK)..).ok_or(error)?;
        let directory = matches!(name, "blobs/" | "blobs/sha256/");
        match header[156] {
            b'0' if !directory => {}
            b'5' if directory && size == 0 => {}
            _ => return Err(error),
        }
        if entries.insert(name, data).is_some() || entries.len() > 8 {
            return Err(error);
        }
    }
    Err(error)
}

fn read_archive(path: &Path, arch: &str) -> Result<Vec<u8>> {
    let meta = fs::metadata(path).map_err(|_| io(arch))?;
    if !meta.is_file() || meta.len() > MAX_ARCHIVE {
        return Err(invalid(
            arch,
            "E-OCI-002",
            "Expected a regular archive of at most 64 MiB",
        ));
    }
    let mut data = Vec::new();
    fs::File::open(path)
        .and_then(|file| file.take(MAX_ARCHIVE + 1).read_to_end(&mut data))
        .map_err(|_| io(arch))?;
    if data.len() as u64 > MAX_ARCHIVE {
        return Err(invalid(arch, "E-OCI-002", "Archive exceeds 64 MiB"));
    }
    Ok(data)
}

fn document(data: &[u8]) -> Input<Value> {
    serde_json::from_slice(data).map_err(|_| "Invalid image JSON")
}

fn blob<'a>(files: &mut Files<'a>, descriptor: &Value, media: &str) -> Input<(&'a str, &'a [u8])> {
    let digest = descriptor["digest"]
        .as_str()
        .and_then(|digest| digest.strip_prefix("sha256:"))
        .filter(|digest| {
            digest.len() == 64
                && digest
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        })
        .ok_or("Invalid SHA-256 descriptor")?;
    if descriptor["mediaType"] != media {
        return Err("Unexpected descriptor media type");
    }
    let (name, bytes) = files
        .remove_entry(format!("{BLOBS}{digest}").as_str())
        .ok_or("Missing descriptor blob")?;
    if descriptor["size"].as_u64() != Some(bytes.len() as u64) || hash(bytes) != digest {
        return Err("Blob size or SHA-256 does not match descriptor");
    }
    Ok((name, bytes))
}

fn single(list: &Value) -> Input<&Value> {
    match list.as_array().map(Vec::as_slice) {
        Some([item]) => Ok(item),
        _ => Err("Expected a single image manifest or layer"),
    }
}

fn inspect(data: &[u8], target: Target) -> Input<(Value, Blobs<'_>)> {
    let mut entries = files(data)?;
    let mut take = |name| -> Input<Value> {
        document(
            entries
                .remove(name)
                .ok_or("Missing image layout metadata")?,
        )
    };
    if take("oci-layout")?["imageLayoutVersion"] != "1.0.0" {
        return Err("Unsupported OCI layout version");
    }
    let index = take("index.json")?;
    let docker = take("manifest.json")?;
    let descriptor = single(&index["manifests"])?;
    let platform = json!({"os":"linux","architecture":target.arch});
    if index["schemaVersion"] != 2
        || index["mediaType"] != INDEX
        || descriptor["platform"] != platform
    {
        return Err("Index platform or media type does not match the requested Linux image");
    }
    let manifest_blob = blob(&mut entries, descriptor, MANIFEST)?;
    let manifest = document(manifest_blob.1)?;
    if manifest["schemaVersion"] != 2
        || manifest["mediaType"] != MANIFEST
        || manifest.get("subject").is_some()
        || manifest.get("artifactType").is_some()
    {
        return Err("Expected an AION OCI image manifest");
    }
    let layer = single(&manifest["layers"])?;
    let config = &manifest["config"];
    for item in [layer, config] {
        if item.as_object().is_none_or(|fields| fields.len() != 3) {
            return Err("Expected an AION config or layer descriptor");
        }
    }
    let config_blob = blob(&mut entries, config, CONFIG)?;
    let layer_blob = blob(&mut entries, layer, LAYER)?;
    let settings = document(config_blob.1)?;
    if settings["os"] != "linux"
        || settings["architecture"] != target.arch
        || settings.get("variant").is_some()
        || settings["rootfs"] != json!({"type":"layers","diff_ids":[layer["digest"]]})
    {
        return Err("Image config platform or root filesystem does not match the manifest");
    }
    let layer_files = files(layer_blob.1)?;
    if layer_files.len() != 1
        || !layer_files
            .get("server")
            .is_some_and(|server| target.matches_elf(server))
    {
        return Err("Layer does not contain a Linux server ELF for the declared architecture");
    }
    let docker = single(&docker)?;
    if docker["Config"] != config_blob.0 || docker["Layers"] != json!([layer_blob.0]) {
        return Err("Docker compatibility manifest refers to different blobs");
    }
    if entries
        .keys()
        .any(|name| !matches!(*name, "blobs/" | "blobs/sha256/"))
    {
        return Err("Unexpected entry in AION image archive");
    }
    let manifest = json!({"mediaType":MANIFEST,"digest":descriptor["digest"],
        "size":descriptor["size"],"platform":platform});
    Ok((manifest, [manifest_blob, config_blob, layer_blob]))
}

pub(crate) fn run(amd64: &Path, arm64: &Path, output: &Path) -> Result<Value> {
    let [amd, arm] = TARGETS;
    let amd_archive = read_archive(amd64, amd.arch)?;
    let arm_archive = read_archive(arm64, arm.arch)?;
    let image = |data, target: Target| {
        inspect(data, target).map_err(|msg| invalid(target.arch, "E-OCI-002", msg))
    };
    let (amd_manifest, amd_blobs) = image(&amd_archive, amd)?;
    let (arm_manifest, arm_blobs) = image(&arm_archive, arm)?;
    let index =
        json!({"schemaVersion":2,"mediaType":INDEX,"manifests":[amd_manifest, arm_manifest]});
    let encoded = index.to_string();

    let error = || io("output");
    let name = output.file_name().ok_or_else(error)?;
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let parent = parent.canonicalize().map_err(|_| error())?;
    let destination = parent.join(name);
    match fs::symlink_metadata(&destination) {
        Ok(_) => {
            return Err(invalid(
                "output",
                "E-OCI-003",
                "OCI output path already exists",
            ));
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return Err(error()),
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| error())?
        .as_nanos();
    let staging = parent.join(format!(".aion-oci-index-{}-{stamp}", std::process::id()));
    fs::create_dir(&staging).map_err(|_| error())?;
    let stage = Stage(staging);
    fs::create_dir_all(stage.0.join(BLOBS)).map_err(|_| error())?;
    let blobs: BTreeMap<_, _> = amd_blobs.into_iter().chain(arm_blobs).collect();
    for (name, bytes) in blobs {
        fs::write(stage.0.join(name), bytes).map_err(|_| error())?;
    }
    fs::write(stage.0.join("oci-layout"), LAYOUT).map_err(|_| error())?;
    fs::write(stage.0.join("index.json"), &encoded).map_err(|_| error())?;
    fs::rename(&stage.0, destination).map_err(|_| error())?;
    Ok(
        json!({"schema_version":"1.0","layout":output,"index_sha256":hash(encoded.as_bytes()),
            "manifests":index["manifests"]}),
    )
}
