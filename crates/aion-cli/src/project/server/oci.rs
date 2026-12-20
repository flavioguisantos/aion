//! Package one compiler-owned static executable in a scratch OCI image.
use super::super::release::tool;
use super::{Checked, Result, Stage, fs, hash, invalid, io, kubernetes, output_parent, smoke};
use serde_json::{Value, json};
use std::path::Path;

pub(super) const MANIFEST: &str = "application/vnd.oci.image.manifest.v1+json";
pub(super) const INDEX: &str = "application/vnd.oci.image.index.v1+json";
pub(super) const CONFIG: &str = "application/vnd.oci.image.config.v1+json";
pub(super) const LAYER: &str = "application/vnd.oci.image.layer.v1.tar";

pub(super) fn check_static(work: &Path) -> Result<()> {
    let headers = tool(work, "readelf", &["-W", "-h", "-l", "-d", "server"])?;
    let text = String::from_utf8_lossy(&headers);
    if !text.contains("ELF64")
        || !text.contains("LOAD")
        || text.contains("INTERP")
        || text.contains("(NEEDED)")
    {
        return Err(invalid(
            "server",
            "E-OCI-001",
            "Expected a static Linux ELF executable",
        ));
    }
    Ok(())
}

fn archive(work: &Path, files: &[&str], mode: &str) -> Result<Vec<u8>> {
    let mut args = vec![
        "--format=ustar",
        "--sort=name",
        "--mtime=@0",
        "--owner=0",
        "--group=0",
        "--numeric-owner",
        mode,
        "-cf",
        "-",
        "--",
    ];
    args.extend_from_slice(files);
    tool(work, "tar", &args)
}

fn blob(layout: &Path, media: &str, data: &[u8]) -> Result<Value> {
    let digest = hash(data);
    fs::write(layout.join("blobs/sha256").join(&digest), data).map_err(|_| io("blobs"))?;
    Ok(json!({"mediaType":media,"digest":format!("sha256:{digest}"),"size":data.len()}))
}

pub(super) fn package(
    root: &Path,
    work: &Path,
    id: &str,
    lock: &str,
    inventory: &str,
    server: &Checked,
    kubernetes: Option<&kubernetes::Config>,
) -> Result<Value> {
    let checks = smoke::exercise(work, &work.join("server"), &server.capabilities)?;
    let platform = server.target;
    let target = platform.id;
    let layout = work.join("image");
    fs::create_dir_all(layout.join("blobs/sha256")).map_err(|_| io("image"))?;
    let binary_hash = hash(&fs::read(work.join("server")).map_err(|_| io("server"))?);
    let layer = blob(&layout, LAYER, &archive(work, &["server"], "--mode=0555")?)?;
    let lock_hash = hash(lock.as_bytes());
    let sbom_hash = hash(inventory.as_bytes());
    let config = json!({
        "architecture":platform.arch,"os":"linux",
        "config":{"User":"65532:65532","Entrypoint":["/server"],"WorkingDir":"/","StopSignal":"SIGTERM",
            "Labels":{"org.aion.lock.sha256":lock_hash,"org.aion.sbom.sha256":sbom_hash}},
        "rootfs":{"type":"layers","diff_ids":[layer["digest"]]}
    });
    let config = blob(&layout, CONFIG, config.to_string().as_bytes())?;
    let manifest = json!({"schemaVersion":2,"mediaType":MANIFEST,"config":config,"layers":[layer]});
    let mut descriptor = blob(&layout, MANIFEST, manifest.to_string().as_bytes())?;
    let tag = format!("aion-server:{}", &binary_hash[..16]);
    descriptor["platform"] = json!({"os":"linux","architecture":platform.arch});
    descriptor["annotations"] = json!({"org.opencontainers.image.ref.name":tag,
        "io.containerd.image.name":format!("docker.io/library/{tag}")});
    let index = json!({"schemaVersion":2,"mediaType":INDEX,"manifests":[descriptor]});
    // Classic Docker importers also read manifest.json. Both manifests refer to the same blobs.
    let path = |d: &Value| format!("blobs/sha256/{}", &d["digest"].as_str().unwrap()[7..]);
    let docker = json!([{"Config":path(&config),"RepoTags":[tag],"Layers":[path(&layer)]}]);
    for (name, doc) in [
        ("oci-layout", json!({"imageLayoutVersion":"1.0.0"})),
        ("index.json", index),
        ("manifest.json", docker),
    ] {
        fs::write(layout.join(name), doc.to_string()).map_err(|_| io(name))?;
    }
    let bytes = archive(
        &layout,
        &["oci-layout", "index.json", "manifest.json", "blobs"],
        "--mode=u=rwX,go=rX",
    )?;
    let parent = output_parent(root, ["out", "server", target, "oci"])?;
    let stage = Stage(parent.join(format!(".stage-{id}")));
    fs::create_dir(&stage.0).map_err(|_| io("out"))?;
    let directory = format!("out/server/{target}/oci/{id}");
    let report = json!({"schema_version":"1.0","product":"server","target":target,
        "archive":format!("{directory}/image.tar"),"archive_sha256":hash(&bytes),"tag":tag,
        "manifest_digest":descriptor["digest"],"config_digest":config["digest"],"layer_digest":layer["digest"],
        "artifact_sha256":binary_hash,"lock_sha256":lock_hash,"sbom_sha256":sbom_hash,
        "passed":checks,"verified":false,"signed":false});
    fs::write(stage.0.join("image.tar"), bytes).map_err(|_| io("out"))?;
    fs::write(stage.0.join("sbom.cdx.json"), inventory).map_err(|_| io("out"))?;
    fs::write(stage.0.join("report.json"), format!("{report:#}\n")).map_err(|_| io("out"))?;
    let report = if let Some(config) = kubernetes {
        let manifest = config.render(&tag, platform.arch);
        let manifest = format!("{manifest:#}\n");
        fs::write(stage.0.join("kubernetes.json"), &manifest).map_err(|_| io("kubernetes.json"))?;
        let report = json!({
            "schema_version":"1.0",
            "manifest":format!("{directory}/kubernetes.json"),
            "manifest_sha256":hash(manifest.as_bytes()),
            "oci":report
        });
        fs::write(
            stage.0.join("kubernetes-report.json"),
            format!("{report:#}\n"),
        )
        .map_err(|_| io("kubernetes-report.json"))?;
        report
    } else {
        report
    };
    fs::rename(&stage.0, parent.join(id)).map_err(|_| io("out"))?;
    Ok(report)
}
