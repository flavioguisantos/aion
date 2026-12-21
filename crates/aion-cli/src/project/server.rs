//! Compile a checked, locked AION health handler with the bundled HTTP adapter.
use super::{
    Result, errors, invalid, io,
    release::{Stage, hash, output_parent},
    resolve, verify_lock,
};
use aion_syntax::m1::{Module, Type};
use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Copy)]
struct Target {
    id: &'static str,
    arch: &'static str,
    triple: &'static str,
    machine: u16,
    native: bool,
}

const TARGETS: [Target; 2] = [
    Target {
        id: "linux-x86_64",
        arch: "amd64",
        triple: "x86_64-unknown-linux-gnu",
        machine: 62,
        native: cfg!(all(
            target_os = "linux",
            target_arch = "x86_64",
            target_env = "gnu"
        )),
    },
    Target {
        id: "linux-arm64",
        arch: "arm64",
        triple: "aarch64-unknown-linux-gnu",
        machine: 183,
        native: cfg!(all(
            target_os = "linux",
            target_arch = "aarch64",
            target_env = "gnu",
            target_endian = "little"
        )),
    },
];

impl Target {
    fn matches_elf(self, header: &[u8]) -> bool {
        header.starts_with(b"\x7fELF\x02\x01\x01")
            && header.get(18..20) == Some(&self.machine.to_le_bytes())
    }

    fn check_elf(self, path: &Path) -> Result<()> {
        use std::io::Read;
        let mut header = [0u8; 20];
        fs::File::open(path)
            .and_then(|mut file| file.read_exact(&mut header))
            .map_err(|_| io("server"))?;
        if !self.matches_elf(&header) {
            return Err(invalid(
                "server",
                "E-BUILD-004",
                "ELF architecture does not match server target",
            ));
        }
        Ok(())
    }
}

pub(super) fn targets() -> impl Iterator<Item = (&'static str, &'static str)> {
    TARGETS.iter().map(|t| (t.id, t.triple))
}

pub(crate) fn from_arch(arch: &str) -> Option<&'static str> {
    TARGETS.iter().find(|t| t.arch == arch).map(|t| t.id)
}
const MANIFEST: &str = "aion.toml";
const RUNTIME_MANIFEST: &str = include_str!("../../../aion-server/Cargo.toml");
const RUNTIME_LOCK: &str = include_str!("../../../aion-server/Cargo.lock");
const RUNTIME_LIB: &str = include_str!("../../../aion-server/src/lib.rs");
const RUNTIME_WORKER: &str = include_str!("../../../aion-server/src/worker.rs");
mod audit;
mod kubernetes;
mod oci;
pub(crate) mod oci_index;
mod osv;
pub(crate) mod sbom;
mod smoke;
pub(crate) use audit::audit;

pub(super) struct Checked {
    target: Target,
    source: String,
    capabilities: Value,
    kubernetes: Option<kubernetes::Config>,
}

pub(super) struct Config {
    target: Target,
    pub(super) cart: bool,
    worker: bool,
    port: u16,
    pod_ipv4: bool,
    metrics_port: Option<u16>,
    paths: [String; 3],
    grace: u64,
    limit: u64,
}

pub(super) fn extract(doc: &mut Value) -> Result<Config> {
    let bad = || {
        invalid(
            MANIFEST,
            "E-SERVER-001",
            "Invalid server target, probe paths or limits",
        )
    };
    let denied = || {
        invalid(
            MANIFEST,
            "E-CAPABILITY-001",
            "Declare exactly one 127.0.0.1:PORT listener",
        )
    };
    let mut caps = doc
        .as_object_mut()
        .ok_or_else(bad)?
        .remove("capabilities")
        .ok_or_else(denied)?;
    let worker = match caps
        .get_mut("server")
        .and_then(Value::as_object_mut)
        .and_then(|c| c.remove("worker_store"))
    {
        None => false,
        Some(Value::String(path)) if path == "receipts" => true,
        _ => {
            return Err(invalid(
                MANIFEST,
                "E-CAPABILITY-001",
                "Expected worker_store = \"receipts\"",
            ));
        }
    };
    let pod_ipv4 = match caps
        .get_mut("server")
        .and_then(Value::as_object_mut)
        .and_then(|c| c.remove("pod_ipv4"))
    {
        None => false,
        Some(Value::Bool(true)) => true,
        _ => {
            return Err(invalid(
                MANIFEST,
                "E-CAPABILITY-001",
                "Expected pod_ipv4 = true or no pod_ipv4 capability",
            ));
        }
    };
    let metrics = caps
        .get_mut("server")
        .and_then(Value::as_object_mut)
        .and_then(|c| c.remove("metrics_listen"));
    let address = caps["server"]["network_listen"][0]
        .as_str()
        .ok_or_else(denied)?;
    let port = address
        .strip_prefix("127.0.0.1:")
        .and_then(|s| s.parse::<u16>().ok())
        .ok_or_else(denied)?;
    if caps != json!({"server":{"network_listen":[format!("127.0.0.1:{port}")]}}) {
        return Err(denied());
    }
    if pod_ipv4 && port < 1024 {
        return Err(invalid(
            MANIFEST,
            "E-CAPABILITY-001",
            "pod_ipv4 requires a fixed unprivileged port (1024–65535)",
        ));
    }
    let metrics_port = metrics
        .map(|value| {
            value
                .as_str()
                .and_then(|s| s.strip_prefix("127.0.0.1:"))
                .and_then(|s| s.parse::<u16>().ok())
                .filter(|p| *p >= 1024 && *p != port && value == format!("127.0.0.1:{p}"))
                .ok_or_else(|| {
                    invalid(
                        MANIFEST,
                        "E-CAPABILITY-001",
                        "metrics_listen requires a distinct loopback port (127.0.0.1:1024–65535)",
                    )
                })
        })
        .transpose()?;
    let product = doc
        .get_mut("products")
        .and_then(|p| p.get_mut("server"))
        .and_then(Value::as_object_mut)
        .ok_or_else(bad)?;
    let target = TARGETS
        .into_iter()
        .find(|t| product.get("targets") == Some(&json!([t.id])))
        .ok_or_else(bad)?;
    let cart = match product.remove("cart") {
        None if !worker => false,
        Some(Value::Bool(true)) => true,
        _ => return Err(bad()),
    };
    let mut path = |key: &str| -> Result<String> {
        let value = product.remove(key).ok_or_else(bad)?;
        let s = value.as_str().ok_or_else(bad)?;
        if !(2..=64).contains(&s.len())
            || !s.starts_with('/')
            || !s[1..]
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
        {
            return Err(bad());
        }
        Ok(s.to_owned())
    };
    let paths = [
        path("health_path")?,
        path("ready_path")?,
        path("startup_path")?,
    ];
    let grace = product
        .remove("grace_ms")
        .and_then(|v| v.as_u64())
        .ok_or_else(bad)?;
    let limit = product
        .remove("max_connections")
        .and_then(|v| v.as_u64())
        .ok_or_else(bad)?;
    if paths[0] == paths[1]
        || paths[0] == paths[2]
        || paths[1] == paths[2]
        || !(1..=30000).contains(&grace)
        || !(1..=256).contains(&limit)
    {
        return Err(bad());
    }
    Ok(Config {
        target,
        cart,
        worker,
        port,
        pod_ipv4,
        metrics_port,
        paths,
        grace,
        limit,
    })
}

impl Config {
    pub(super) fn emit(
        &self,
        module: &Module<'_>,
        source: &str,
        pricing: Option<&super::Package>,
    ) -> Result<Checked> {
        if !module.functions.iter().any(|f| {
            f.public && f.name.text == "health" && f.params.is_empty() && f.result == Type::Bool
        }) {
            return Err(invalid(
                "src/main.aion",
                "E-SERVER-002",
                "Expected pub fn health() -> bool",
            ));
        }
        let (code, callback) = if self.cart {
            let required = || {
                invalid(
                    "src/main.aion",
                    "E-SERVER-003",
                    "Cart needs core pricing::total and public quote(i32,i32,i32) -> i32",
                )
            };
            let leaf = pricing
                .filter(|p| p.profile == super::Profile::Core && p.deps.is_empty())
                .ok_or_else(required)?;
            if !module
                .imports
                .iter()
                .any(|(p, f)| p.text == "pricing" && f.text == "total")
                || !module.functions.iter().any(|f| {
                    f.public
                        && f.name.text == "quote"
                        && f.params.len() == 3
                        && f.params.iter().all(|(_, ty)| *ty == Type::I32)
                        && f.result == Type::I32
                })
            {
                return Err(required());
            }
            (
                aion_ir::emit_with_scalar_library(source, &leaf.source),
                "Some(aion::aion_quote::<()>)",
            )
        } else {
            (aion_ir::emit_resource_module(source), "None")
        };
        let code = code.map_err(|ds| errors("src/main.aion", ds))?;
        let Self {
            port,
            pod_ipv4,
            metrics_port,
            worker,
            paths,
            grace,
            limit,
            ..
        } = self;
        let source = format!(
            r#"{code}
fn main() {{
    let config=aion_server::Config{{port:{port},pod_ipv4:{pod_ipv4},metrics_port:{metrics_port:?},paths:{paths:?},grace_ms:{grace},max_connections:{limit},quote:{callback},worker:{worker}}};
    if let Err(error)=aion_server::run(config,aion::aion_health::<()>) {{
        eprintln!("{{{{\"event\":\"server_error\",\"kind\":\"{{:?}}\"}}}}",error.kind());
        std::process::exit(1);
    }}
}}
"#
        );
        let mut capabilities = json!({
            "network_listen":format!("127.0.0.1:{port}"),
            "worker_store":worker.then_some("receipts"),
            "cart":self.cart, "max_connections":limit,"grace_ms":grace,
            "probe_paths":paths
        });
        if let Some(port) = metrics_port {
            capabilities["metrics_listen"] = json!(format!("127.0.0.1:{port}"));
        }
        let kubernetes = pod_ipv4.then(|| {
            capabilities["pod_ipv4"] = json!(true);
            kubernetes::Config {
                port: *port,
                paths: paths.clone(),
                grace_ms: *grace,
            }
        });
        Ok(Checked {
            target: self.target,
            source,
            capabilities,
            kubernetes,
        })
    }
}

#[derive(PartialEq)]
pub(crate) enum Mode {
    Dev,
    Test,
    Oci,
    Kubernetes,
}

pub(crate) fn run(dir: &Path, target: &str, mode: Mode) -> Result<Value> {
    let root = dir.canonicalize().map_err(|_| io(MANIFEST))?;
    let graph = resolve(&root, None)?;
    let server = graph
        .server
        .as_ref()
        .ok_or_else(|| invalid(MANIFEST, "E-SERVER-001", "Expected a server project"))?;
    let platform = server.target;
    if target != platform.id {
        return Err(invalid(
            MANIFEST,
            "E-TARGET-001",
            "Requested target differs from the server manifest",
        ));
    }
    verify_lock(&root, &graph, false, true)?;
    let kubernetes = if mode == Mode::Kubernetes {
        Some(server.kubernetes.as_ref().ok_or_else(|| {
            invalid(
                MANIFEST,
                "E-CAPABILITY-001",
                "Kubernetes packaging requires capabilities.server.pod_ipv4 = true",
            )
        })?)
    } else {
        None
    };
    let static_image = mode == Mode::Oci || kubernetes.is_some();
    let runtime = audit::runtime()?;
    if !platform.native {
        return Err(invalid(
            MANIFEST,
            "E-HOST-001",
            "Use an isolated Linux GNU host matching the server architecture",
        ));
    }
    let id = format!(
        "{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| io("out"))?
            .as_nanos()
    );
    // Never discover Cargo configuration or build scripts in the AION project.
    let scratch = Path::new("/tmp").join(format!("aion-server-{id}"));
    let mut builder = fs::DirBuilder::new();
    builder.recursive(false);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(&scratch).map_err(|_| io("build"))?;
    let work = Stage(scratch);
    fs::create_dir(work.0.join("src")).map_err(|_| io("build"))?;
    for (path, data) in [
        ("Cargo.toml", RUNTIME_MANIFEST),
        ("Cargo.lock", RUNTIME_LOCK),
        ("src/lib.rs", RUNTIME_LIB),
        ("src/worker.rs", RUNTIME_WORKER),
        ("src/main.rs", server.source.as_str()),
    ] {
        fs::write(work.0.join(path), data).map_err(|_| io(path))?;
    }
    let mut cargo = Command::new("timeout");
    cargo.current_dir(&work.0).env_clear().args([
        "-k",
        "3",
        "180",
        "cargo",
        "build",
        "--locked",
        "--offline",
        "--target-dir",
        "target",
    ]);
    cargo.args(["--target", platform.triple]);
    if static_image {
        cargo.arg("--release").env("SOURCE_DATE_EPOCH", "0").env(
            "RUSTFLAGS",
            format!(
                "-C target-feature=+crt-static -C strip=symbols --remap-path-prefix={}=/aion",
                work.0.display()
            ),
        );
    }
    cargo
        .env("RUSTUP_TOOLCHAIN", "1.90.0")
        .env("RUSTUP_AUTO_INSTALL", "0");
    for key in ["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"] {
        if let Some(value) = std::env::var_os(key) {
            cargo.env(key, value);
        }
    }
    let failed = || {
        invalid(
            MANIFEST,
            "E-BUILD-001",
            "Server compilation failed. Check the pinned Rust toolchain and offline runtime cache",
        )
    };
    let result = cargo.output().map_err(|_| failed())?;
    if !result.status.success() {
        return Err(failed());
    }
    let compiled = work.0.join("target").join(platform.triple);
    if static_image {
        let executable = work.0.join("server");
        fs::copy(compiled.join("release/aion-server"), &executable).map_err(|_| failed())?;
        platform.check_elf(&executable)?;
        oci::check_static(&work.0)?;
        let inventory = sbom::generate(&graph.lock, &runtime, target)?;
        return oci::package(
            &root,
            &work.0,
            &id,
            &graph.lock,
            &inventory,
            server,
            kubernetes,
        );
    }
    let executable = compiled.join("debug/aion-server");
    platform.check_elf(&executable)?;
    if mode == Mode::Test {
        let digest = hash(&fs::read(&executable).map_err(|_| io("server"))?);
        let checks = smoke::exercise(&work.0, &executable, &server.capabilities)?;
        return Ok(json!({
            "schema_version":"1.0","scope":"server","target":target,"verified":false,
            "tests":checks.len(),"passed":checks,"artifact_sha256":digest,
            "lock_sha256":hash(graph.lock.as_bytes())
        }));
    }
    let parent = output_parent(&root, ["out", "server", target, "dev"])?;
    let tmp = parent.join(format!(".stage-{id}"));
    fs::create_dir(&tmp).map_err(|_| io("out"))?;
    let stage = Stage(tmp);
    let bin = stage.0.join("server");
    fs::copy(executable, &bin).map_err(|_| io("out"))?;
    let bytes = fs::read(bin).map_err(|_| io("server"))?;
    if !bytes.starts_with(b"\x7fELF") {
        return Err(failed());
    }
    let inventory = sbom::generate(&graph.lock, &runtime, target)?;
    fs::write(stage.0.join("sbom.cdx.json"), &inventory).map_err(|_| io("out"))?;
    let report = json!({"schema_version":"1.1","profile":"dev","product":"server","target":target,
        "sbom":format!("out/server/{target}/dev/{id}/sbom.cdx.json"),"sbom_sha256":hash(inventory.as_bytes()),
        "artifact":format!("out/server/{target}/dev/{id}/server"),"artifact_sha256":hash(&bytes),
        "lock_sha256":hash(graph.lock.as_bytes()),"verified":false});
    fs::write(stage.0.join("report.json"), format!("{report:#}\n")).map_err(|_| io("out"))?;
    fs::rename(&stage.0, parent.join(id)).map_err(|_| io("out"))?;
    Ok(report)
}
