//! Local scalar candidates only. No signing, certification or publication.
use super::{Report, Result, invalid, io, resolve, verify_lock};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

pub(super) const WASI: &str = "wasm32-wasip1";
pub(super) const SUITE: &str = "release-tests.json";
const FLAGS: [&str; 6] = [
    "--edition=2024",
    "--crate-name",
    "aion_app",
    "-C",
    "opt-level=2",
    "-Cdebuginfo=0",
];

pub(super) fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

struct Case {
    args: Vec<i32>,
    expected: String,
}
struct Inputs {
    lock: String,
    tests: String,
    source: String,
    cases: Vec<Case>,
}

fn gate(code: &str, message: &str) -> Report {
    Report::fail(
        1,
        code,
        None,
        message,
        "Inspect the locked inputs, test suite and isolated build environment",
    )
}

fn prepare(root: &Path, target: &str) -> Result<Inputs> {
    let graph = resolve(root, Some(target))?;
    verify_lock(root, &graph, false, true)?;
    let program = graph
        .program
        .ok_or_else(|| gate("E-LINK-001", "Missing program"))?;
    let bad = || {
        invalid(
            SUITE,
            "E-SUITE-001",
            "Expected 1 to 256 rows of i32 arguments followed by an expected string",
        )
    };
    let tests = graph.tests.ok_or_else(bad)?;
    let rows: Vec<Vec<Value>> = serde_json::from_str(&tests).map_err(|_| bad())?;
    if !(1..=256).contains(&rows.len()) {
        return Err(bad());
    }
    let mut cases = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let (expected, inputs) = row.split_last().ok_or_else(bad)?;
        let expected = expected.as_str().ok_or_else(bad)?;
        let args = inputs
            .iter()
            .map(|v| {
                v.as_i64()
                    .and_then(|n| i32::try_from(n).ok())
                    .ok_or_else(bad)
            })
            .collect::<Result<Vec<_>>>()?;
        let actual = match program.evaluate(&args) {
            Ok(v) => v.to_string(),
            Err(e) if e.code == "E-OVERFLOW" || e.code.starts_with("E-DOMAIN-") => e.code,
            Err(_) => return Err(bad()),
        };
        if actual != expected {
            return Err(invalid(
                SUITE,
                "E-TEST-001",
                &format!("Reference test {} failed, got {actual}", index + 1),
            ));
        }
        cases.push(Case {
            args,
            expected: expected.into(),
        });
    }
    let source = program
        .emit_adapter(target)
        .map_err(|e| gate("E-LINK-001", &e.code))?;
    Ok(Inputs {
        lock: graph.lock,
        tests,
        source,
        cases,
    })
}

pub(super) struct Stage(pub(super) PathBuf);
impl Drop for Stage {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn output_parent(root: &Path, parts: [&str; 4]) -> Result<PathBuf> {
    let mut path = root.to_owned();
    for part in parts {
        path.push(part);
        match fs::create_dir(&path) {
            Ok(()) => (),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
            Err(_) => return Err(io("out")),
        }
        if path.is_symlink() || !path.is_dir() {
            return Err(io("out"));
        }
    }
    Ok(path)
}

// GNU timeout bounds tool and adapter execution. Only fixed tools and compiler-owned
// paths are used. Use a trusted toolchain PATH inside an isolated, private workspace.
pub(super) fn tool(dir: &Path, bin: &str, args: &[&str]) -> Result<Vec<u8>> {
    let output = Command::new("timeout")
        .args(["-k", "2", "30", bin])
        .args(args)
        .current_dir(dir)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("LC_ALL", "C")
        .env("SOURCE_DATE_EPOCH", "0")
        .output()
        .map_err(|_| gate("E-BUILD-001", "Cannot start isolated tool"))?;
    if !output.status.success() {
        return Err(gate(
            "E-BUILD-001",
            &format!("{bin} failed or timed out ({})", output.status),
        ));
    }
    Ok(output.stdout)
}
fn version(dir: &Path, bin: &str) -> Result<String> {
    let bytes = tool(dir, bin, &["--version"])?;
    Ok(String::from_utf8_lossy(&bytes)
        .lines()
        .next()
        .unwrap_or("")
        .to_owned())
}

fn compile(dir: &Path, inputs: &Inputs, triple: &str, wasm: bool) -> Result<String> {
    fs::create_dir(dir).map_err(|_| io("out"))?;
    fs::write(dir.join("main.rs"), &inputs.source).map_err(|_| io("main.rs"))?;
    let mut flags = FLAGS.to_vec();
    flags.extend(["--target", triple, "main.rs", "-o", "app"]);
    tool(dir, "rustc", &flags)?;
    let artifact = dir.join("app");
    let bytes = fs::read(&artifact).map_err(|_| io("app"))?;
    if !bytes.starts_with(if wasm { b"\0asm" } else { b"\x7fELF" }) {
        return Err(gate("E-BUILD-002", "Unexpected binary format"));
    }
    let digest = hash(&bytes);
    for (index, case) in inputs.cases.iter().enumerate() {
        let args: Vec<_> = case.args.iter().map(i32::to_string).collect();
        let mut command = if wasm {
            vec![
                "--no-warnings",
                "-e",
                include_str!("../../../../tests/wasi.cjs"),
                "--",
                "aion",
                "app",
            ]
        } else {
            vec![]
        };
        command.extend(args.iter().map(String::as_str));
        let stdout = tool(dir, if wasm { "node" } else { "./app" }, &command)?;
        if stdout != format!("{}\n", case.expected).as_bytes() {
            return Err(gate(
                "E-TEST-002",
                &format!("Target test {} failed", index + 1),
            ));
        }
    }
    if hash(&fs::read(artifact).map_err(|_| io("app"))?) != digest {
        return Err(gate("E-BUILD-003", "Artifact changed during tests"));
    }
    Ok(digest)
}

pub(crate) fn run(dir: &Path, target: &str, build: bool) -> Result<Value> {
    let root = dir.canonicalize().map_err(|_| io("aion.toml"))?;
    let first = prepare(&root, target)?;
    let count = first.cases.len();
    if !build {
        return Ok(
            json!({"schema_version":"1.0","scope":"reference","target":target,"tests":count}),
        );
    }
    if !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        return Err(gate(
            "E-HOST-001",
            "Use an isolated Linux x86_64 build host",
        ));
    }
    let (triple, wasm) = match target {
        "linux-x86_64" => ("x86_64-unknown-linux-gnu", false),
        WASI => (WASI, true),
        _ => return Err(gate("E-TARGET-001", "Unsupported build target")),
    };
    let parent = output_parent(&root, ["out", "cli", target, "release"])?;
    let id = format!(
        "{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| io("out"))?
            .as_nanos()
    );
    let work = parent.join(format!(".stage-{id}"));
    fs::create_dir(&work).map_err(|_| io("out"))?;
    let stage = Stage(work);
    let rust = version(&stage.0, "rustc")?;
    if !rust.starts_with("rustc 1.90.0 ") {
        return Err(gate("E-BUILD-001", "Expected Rust 1.90.0"));
    }
    let runtime = if wasm {
        version(&stage.0, "node")?
    } else {
        version(&stage.0, "ldd")?
    };
    let linker = if wasm {
        format!("rust-lld bundled with {rust}")
    } else {
        version(&stage.0, "ld")?
    };
    let a = compile(&stage.0.join("first"), &first, triple, wasm)?;
    let second = prepare(&root, target)?;
    if first.lock != second.lock || first.source != second.source || first.tests != second.tests {
        return Err(gate("E-BUILD-003", "Build inputs changed between runs"));
    }
    let b = compile(&stage.0.join("second"), &second, triple, wasm)?;
    if a != b {
        return Err(gate("E-BUILD-003", "Independent builds differ"));
    }
    let bundle = stage.0.join("candidate");
    fs::create_dir(&bundle).map_err(|_| io("out"))?;
    let file = if wasm { "app.wasm" } else { "app" };
    fs::rename(stage.0.join("first/app"), bundle.join(file)).map_err(|_| io("out"))?;
    if hash(&fs::read(bundle.join(file)).map_err(|_| io("out"))?) != a {
        return Err(gate("E-BUILD-003", "Candidate changed after testing"));
    }
    let current = prepare(&root, target)?;
    if current.lock != first.lock || current.source != first.source || current.tests != first.tests
    {
        return Err(gate("E-BUILD-003", "Project changed during target tests"));
    }
    let report = json!({
        "schema_version":"1.0","status":"experimental","profile":"release","product":"cli",
        "target":target,"abi":triple,"host":"linux-x86_64","aion":env!("CARGO_PKG_VERSION"),
        "rustc":rust,"linker":linker,"runtime":runtime,"flags":FLAGS,
        "lock_sha256":hash(first.lock.as_bytes()),"tests_sha256":hash(first.tests.as_bytes()),
        "generated_sha256":hash(first.source.as_bytes()),"builds":[a,b],"tests_per_build":count,
        "directory":format!("out/cli/{target}/release/{id}"),"artifact":file,"artifact_sha256":a,
        "verified":false,"signed":false,"exceptions":[]
    });
    fs::write(bundle.join("report.json"), format!("{report:#}\n")).map_err(|_| io("out"))?;
    fs::rename(bundle, parent.join(id)).map_err(|_| io("out"))?;
    Ok(report)
}
