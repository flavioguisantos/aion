mod mcp;
mod project;
mod workflow;
use aion_syntax::{Diagnostic, Position};
use serde_json::{Value, json};
use std::{
    env,
    fs::{self, File},
    io::{Read, Write},
    path::Path,
    process::ExitCode,
};

const HELP: &str = "aion new <name> [--template cli|server|cart-server] [--target linux-x86_64|linux-arm64 (servers)]\naion check <file> [--json] [--syntax-only]\naion check <directory> [--locked] [--json]\naion lock <directory> [--json]\naion package oci [directory] --product server --arch amd64|arm64 [--json]\naion package kubernetes [directory] --product server --arch amd64|arm64 [--json]\naion package oci-index --amd64 FILE --arm64 FILE --output DIRECTORY [--json]\naion sbom [directory] [--check FILE] [--json] (server only)\naion audit [directory] [--dependencies] [--capabilities] [--vulnerabilities INDEX] [--json] (server only)\naion probe <file> emit-resource\naion probe <directory> --target <target> (emit | eval [integers...])\naion test [directory] --target <target> [--json]\naion build [directory] --profile dev --target linux-x86_64|linux-arm64 [--json] (server only)\naion build [directory] --profile release --target <target> [--json] (isolated Linux only, executes tests)\naion mcp serve --transport stdio [--workspace <absolute-project-directory>]\naion workflow plan [--ui] [--database] [--infrastructure] [--public-docs] (JSON)\naion workflow init <new-directory> [--ui] [--database] [--infrastructure] [--public-docs] (JSON)\naion workflow status <directory> (JSON)\naion workflow report <directory> (JSON)\naion workflow transition <directory> <role> running|blocked|failed --revision <n> (JSON)\naion workflow transition <directory> <role> passed --revision <n> --evidence 1=REF [--evidence 2=REF ...] [--artifact N=REF ...] (JSON, evidence per gate, optional artifact per deliverable)\naion workflow retry <directory> <role> --revision <n> (JSON, failed roles only)\naion workflow pause <directory> --revision <n> (JSON)\naion workflow resume <directory> --revision <n> (JSON)\naion workflow cancel <directory> --revision <n> (JSON, terminal)\n--syntax-only selects the original 0.1 grammar and JSON 1.0.";
const LIMIT: u64 = 1_048_576;

struct Report {
    status: u8,
    diagnostics: Vec<Value>,
}
impl Report {
    fn ok() -> Self {
        Self {
            status: 0,
            diagnostics: vec![],
        }
    }
    fn fail(status: u8, code: &str, file: Option<&str>, message: &str, hint: &str) -> Self {
        Self {
            status,
            diagnostics: vec![json!({
                "code":code,"severity":"error","file":file,"range":null,
                "message":message,"cause":message,"suggestions":[{"description":hint}],
                "spec":"docs/language/spec.md#cli"
            })],
        }
    }
    fn emit_json(self, version: &str, scope: &str) -> ExitCode {
        println!(
            "{}",
            json!({"schema_version":version,"scope":scope,"diagnostics":self.diagnostics})
        );
        ExitCode::from(self.status)
    }
    fn emit(self, machine: bool, semantic: bool) -> ExitCode {
        if machine {
            return if semantic {
                self.emit_json("1.1", "semantic")
            } else {
                self.emit_json("1.0", "syntax")
            };
        }
        if self.status == 0 {
            eprintln!("OK");
        } else {
            for d in self.diagnostics {
                let file = d["file"].as_str().unwrap_or("aion");
                let loc = &d["range"]["start"];
                let pos = if loc.is_null() {
                    String::new()
                } else {
                    format!(":{}:{}", loc["line"], loc["column"])
                };
                eprintln!(
                    "{file}{pos}: {}: {}. {}",
                    d["code"].as_str().unwrap(),
                    d["message"].as_str().unwrap(),
                    d["suggestions"][0]["description"].as_str().unwrap()
                );
                if let Some(start) = d.pointer("/related/0/start") {
                    eprintln!("  declaration at {}:{}", start["line"], start["column"]);
                }
            }
        }
        ExitCode::from(self.status)
    }
}

fn diagnostic(file: &str, d: Diagnostic) -> Value {
    let pos = |p: Position| json!({"line":p.line,"column":p.column});
    let cause = match d.code {
        "E-LEX-001" => "Character outside the experimental token set",
        "E-LEX-002" => "Decimal literal outside the supported range",
        "E-PARSE-002" => "Expression nesting or tree height exceeds the limit",
        "E-RESOLVE-001" => "Value is not in the current lexical scope",
        "E-RESOLVE-002" => "This name was already declared in the same scope",
        "E-RESOLVE-003" => "No function signature matches this name",
        "E-MUT-001" => "Parameters and let bindings are immutable",
        "E-CALL-001" => "Argument count differs from the signature",
        "E-TYPE-001" => "Implicit conversions are not allowed",
        "E-IMPORT-001" | "E-IMPORT-002" => {
            "Imports require a direct dependency and a public function"
        }
        "E-EFFECT-001" => "The caller does not declare all required effects",
        "E-OWN-001" | "E-OWN-002" | "E-OWN-003" => "Resource ownership rules prohibit this access",
        _ => "Input does not match the experimental grammar",
    };
    let spec = if d.code.starts_with("E-LEX") || d.code.starts_with("E-PARSE") {
        "docs/language/spec.md#grammar"
    } else {
        "docs/language/spec.md#semantics"
    };
    let mut value = json!({"code":d.code,"severity":"error","file":file,
        "range":{"start":pos(d.span.start),"end":pos(d.span.end)},
        "message":d.message,"cause":cause,"suggestions":[{"description":d.suggestion}],
        "spec":spec});
    if let Some(span) = d.related {
        value["related"] = json!([{"start":pos(span.start),"end":pos(span.end)}]);
    }
    value
}

fn read_source(path: &str) -> Result<(String, String), Report> {
    let p = Path::new(path);
    let cwd = env::current_dir().ok();
    let file = cwd
        .as_ref()
        .and_then(|root| p.strip_prefix(root).ok())
        .unwrap_or_else(|| {
            if p.is_absolute() {
                Path::new(p.file_name().unwrap_or_default())
            } else {
                p
            }
        });
    let name = file.to_string_lossy().replace('\\', "/");
    let fail = |msg: &str| {
        Report::fail(
            3,
            "E-IO-001",
            Some(&name),
            msg,
            "Provide a readable regular file",
        )
    };
    if !p.is_file() {
        return Err(fail("Source is missing or not a regular file"));
    }
    let mut bytes = Vec::new();
    if File::open(p)
        .and_then(|f| f.take(LIMIT + 1).read_to_end(&mut bytes))
        .is_err()
    {
        return Err(fail("Cannot read source"));
    }
    if bytes.len() as u64 > LIMIT {
        return Err(Report::fail(
            4,
            "E-LIMIT-001",
            Some(&name),
            "Source exceeds 1 MiB",
            "Split the source into smaller files",
        ));
    }
    let Ok(source) = String::from_utf8(bytes) else {
        return Err(Report::fail(
            1,
            "E-LEX-003",
            Some(&name),
            "Invalid UTF-8",
            "Save the source as UTF-8",
        ));
    };
    Ok((name, source))
}

fn check(path: &str, semantic: bool) -> Report {
    let (name, source) = match read_source(path) {
        Ok(input) => input,
        Err(report) => return report,
    };
    let result = if semantic {
        aion_syntax::check(&source)
    } else {
        aion_syntax::parse(&source).map(|_| ())
    };
    match result {
        Ok(_) => Report::ok(),
        Err(errors) => Report {
            status: 1,
            diagnostics: errors.into_iter().map(|d| diagnostic(&name, d)).collect(),
        },
    }
}

fn valid_name(name: &str) -> bool {
    name.len() <= 64
        && name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
        && !matches!(name, "module" | "fn" | "pub" | "let" | "return" | "i32")
}

fn create(name: &str, template: &str, target: &str) -> Report {
    let module = name.replace('-', "_");
    if !valid_name(name) || (template == "cart-server" && name == "pricing") {
        return Report::fail(
            2,
            "E-NAME-001",
            None,
            "Invalid project name",
            "Start with an ASCII letter and use up to 64 letters, digits, hyphens or underscores; avoid keywords",
        );
    }
    let dir = Path::new(name);
    if let Err(e) = fs::create_dir(dir) {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            return Report::fail(
                2,
                "E-NEW-001",
                Some(name),
                "Destination already exists",
                "Choose an unused project name",
            );
        }
        return Report::fail(
            3,
            "E-IO-002",
            Some(name),
            "Cannot create directory",
            "Check permissions and project name",
        );
    }
    let write = || -> std::io::Result<()> {
        fs::create_dir(dir.join("src"))?;
        let (manifest, entry) = if template == "cart-server" {
            fs::create_dir_all(dir.join("packages/pricing/src"))?;
            for (path, data) in [
                (
                    "packages/pricing/aion.toml",
                    include_str!("../../../examples/shared-cart/packages/pricing/aion.toml"),
                ),
                (
                    "packages/pricing/src/lib.aion",
                    include_str!("../../../examples/shared-cart/packages/pricing/src/lib.aion"),
                ),
            ] {
                File::create_new(dir.join(path))?.write_all(data.as_bytes())?;
            }
            (
                include_str!("../../../examples/shared-cart/server/aion.toml"),
                include_str!("../../../examples/shared-cart/server/src/main.aion"),
            )
        } else if template == "server" {
            (
                include_str!("../../../templates/server/aion.toml"),
                include_str!("../../../templates/server/src/main.aion"),
            )
        } else {
            (
                include_str!("../../../templates/cli/aion.toml"),
                include_str!("../../../templates/cli/src/main.aion"),
            )
        };
        for (path, data) in [
            (
                "aion.toml",
                manifest
                    .replace("linux-x86_64", target)
                    .replace("hello", name),
            ),
            ("src/main.aion", entry.replace("hello", &module)),
        ] {
            File::create_new(dir.join(path))?.write_all(data.as_bytes())?;
        }
        Ok(())
    };
    if write().is_err() {
        return Report::fail(
            3,
            "E-IO-002",
            Some(name),
            "Incomplete project",
            "Inspect the newly created directory before retrying",
        );
    }
    Report::ok()
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let machine = args.iter().any(|s| s == "--json");
    let usage = || Report::fail(2, "E-USAGE-001", None, "Invalid arguments", HELP);
    let parsed = args.iter().map(|s| s.to_str()).collect::<Option<Vec<_>>>();
    if args.first().is_some_and(|s| s == "workflow") {
        let command = args.get(1).and_then(|s| s.to_str());
        if matches!(
            command,
            Some(
                "init"
                    | "status"
                    | "report"
                    | "transition"
                    | "retry"
                    | "pause"
                    | "resume"
                    | "cancel"
            )
        ) {
            return match workflow::state::run(parsed.as_deref().unwrap_or_default()) {
                Ok(output) => {
                    println!("{output}");
                    ExitCode::SUCCESS
                }
                Err(error) if command == Some("report") => {
                    error.emit_json(workflow::state::REPORT_SCHEMA, "workflow.report")
                }
                Err(error) => error.emit_json(workflow::state::SCHEMA, "workflow.state"),
            };
        }
        let plan = match parsed.as_deref() {
            Some(["workflow", "plan", flags @ ..]) => workflow::plan(flags),
            _ => None,
        };
        let Some(plan) = plan else {
            return usage().emit_json("1.0", "workflow.plan");
        };
        println!("{plan}");
        return ExitCode::SUCCESS;
    }
    let Some(args) = parsed else {
        return usage().emit(machine, false);
    };
    let semantic =
        matches!(args.first(), Some(&"check" | &"lock")) && !args.contains(&"--syntax-only");
    let report = match args.as_slice() {
        ["mcp", "serve", "--transport", "stdio", rest @ ..] => {
            let snapshot = match rest {
                [] => None,
                ["--workspace", root] => {
                    let Some(snapshot) = project::snapshot(root) else {
                        eprintln!(
                            "Cannot inspect workspace. Check the absolute directory and aion.toml"
                        );
                        return ExitCode::from(3);
                    };
                    Some(snapshot)
                }
                _ => return usage().emit(false, false),
            };
            return match mcp::serve(snapshot) {
                Ok(()) => ExitCode::SUCCESS,
                Err(_) => {
                    eprintln!("MCP stdio failure");
                    ExitCode::from(3)
                }
            };
        }
        [] | ["--help"] | ["-h"] => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
        ["new", name] => create(name, "cli", "linux-x86_64"),
        [
            "new",
            name,
            "--template",
            template @ ("server" | "cart-server"),
            "--target",
            target @ ("linux-x86_64" | "linux-arm64"),
        ] => create(name, template, target),
        ["package", "oci-index", rest @ ..] => {
            let rest = rest.strip_suffix(&["--json"]).unwrap_or(rest);
            let mut amd = None;
            let mut arm = None;
            let mut output = None;
            for pair in rest.chunks(2) {
                let (slot, path) = match pair {
                    ["--amd64", path] => (&mut amd, path),
                    ["--arm64", path] => (&mut arm, path),
                    ["--output", path] => (&mut output, path),
                    _ => return usage().emit(machine, true),
                };
                if path.is_empty()
                    || path.starts_with('-')
                    || slot.replace(Path::new(path)).is_some()
                {
                    return usage().emit(machine, true);
                }
            }
            let (Some(amd), Some(arm), Some(output)) = (amd, arm, output) else {
                return usage().emit(machine, true);
            };
            return match project::server::oci_index::run(amd, arm, output) {
                Ok(report) => {
                    if machine {
                        println!("{report}");
                    } else {
                        eprintln!("Local OCI layout at {}", output.display());
                    }
                    ExitCode::SUCCESS
                }
                Err(report) => report.emit(machine, true),
            };
        }
        ["package", package @ ("oci" | "kubernetes"), rest @ ..] => {
            let rest = rest.strip_suffix(&["--json"]).unwrap_or(rest);
            let (dir, flags) = match rest {
                [dir, flags @ ..] if !dir.starts_with('-') => (*dir, flags),
                _ => (".", rest),
            };
            let arch = match flags {
                ["--product", "server", "--arch", arch]
                | ["--arch", arch, "--product", "server"] => *arch,
                _ => return usage().emit(machine, true),
            };
            let Some(target) = project::server::from_arch(arch) else {
                return usage().emit(machine, true);
            };
            let kubernetes = *package == "kubernetes";
            let mode = if kubernetes {
                project::server::Mode::Kubernetes
            } else {
                project::server::Mode::Oci
            };
            return match project::server::run(Path::new(dir), target, mode) {
                Ok(report) => {
                    if machine {
                        println!("{report}");
                    } else if kubernetes {
                        eprintln!(
                            "Local OCI archive: {}",
                            report["oci"]["archive"].as_str().unwrap()
                        );
                        eprintln!(
                            "Kubernetes manifests: {}",
                            report["manifest"].as_str().unwrap()
                        );
                    } else {
                        eprintln!("Local OCI archive: {}", report["archive"].as_str().unwrap());
                    }
                    ExitCode::SUCCESS
                }
                Err(report) => report.emit(machine, true),
            };
        }
        ["sbom", rest @ ..] => {
            let rest = rest.strip_suffix(&["--json"]).unwrap_or(rest);
            let (dir, flags) = match rest {
                [dir, flags @ ..] if !dir.starts_with('-') => (*dir, flags),
                _ => (".", rest),
            };
            let check = match flags {
                [] => None,
                ["--check", file] if !file.starts_with('-') => Some(Path::new(file)),
                _ => return usage().emit(machine, true),
            };
            return match project::server::sbom::run(Path::new(dir), check) {
                Ok(document) => {
                    print!("{document}");
                    ExitCode::SUCCESS
                }
                Err(report) => report.emit(machine, true),
            };
        }
        ["audit", rest @ ..] => {
            let (dir, flags) = match rest {
                [dir, flags @ ..] if !dir.starts_with('-') => (*dir, flags),
                _ => (".", rest),
            };
            let mut flags = flags.iter().copied();
            let mut seen = std::collections::BTreeSet::new();
            let mut index = None;
            while let Some(flag) = flags.next() {
                if !seen.insert(flag) {
                    return usage().emit(machine, true);
                }
                match flag {
                    "--dependencies" | "--capabilities" | "--json" => (),
                    "--vulnerabilities" => {
                        let Some(file) = flags
                            .next()
                            .filter(|s| !s.is_empty() && !s.starts_with('-'))
                        else {
                            return usage().emit(machine, true);
                        };
                        index = Some(Path::new(file));
                    }
                    _ => return usage().emit(machine, true),
                }
            }
            return match project::server::audit(Path::new(dir), index) {
                Ok(report) => {
                    let findings = report["vulnerability_scan"]["findings"].as_array();
                    if machine {
                        println!("{report}");
                    } else if let Some(items) = findings {
                        eprintln!("OSV advisory matches: {}. Unverified.", items.len());
                        for item in items {
                            eprintln!("{} {} {}", item["name"], item["version"], item["id"]);
                        }
                    } else {
                        eprintln!(
                            "Offline server checks passed. Vulnerability scan pending. Unverified."
                        );
                    }
                    if findings.is_some_and(|items| !items.is_empty()) {
                        ExitCode::FAILURE
                    } else {
                        ExitCode::SUCCESS
                    }
                }
                Err(report) => report.emit(machine, true),
            };
        }
        [
            "new",
            name,
            "--template",
            template @ ("cli" | "server" | "cart-server"),
        ] => create(name, template, "linux-x86_64"),
        [cmd @ ("test" | "build"), rest @ ..] if rest.iter().any(|s| *s != "--json") => {
            let (dir, opts) = match rest {
                [path, opts @ ..] if !path.starts_with('-') => (*path, opts),
                _ => (".", rest),
            };
            let opts = opts.strip_suffix(&["--json"]).unwrap_or(opts);
            let target = match (*cmd, opts) {
                (
                    "build",
                    ["--target", target, "--profile", "dev"]
                    | ["--profile", "dev", "--target", target],
                ) => {
                    return match project::server::run(
                        Path::new(dir),
                        target,
                        project::server::Mode::Dev,
                    ) {
                        Ok(summary) => {
                            if machine {
                                println!("{summary}");
                            } else {
                                eprintln!(
                                    "Server executable: {}",
                                    summary["artifact"].as_str().unwrap()
                                );
                            }
                            ExitCode::SUCCESS
                        }
                        Err(report) => report.emit(machine, true),
                    };
                }
                ("test", ["--target", target])
                | (
                    "build",
                    ["--target", target, "--profile", "release"]
                    | ["--profile", "release", "--target", target],
                ) => target,
                _ => return usage().emit(machine, true),
            };
            let result = if *cmd == "test" {
                project::test(Path::new(dir), target)
            } else {
                project::release::run(Path::new(dir), target, true)
            };
            return match result {
                Ok(summary) => {
                    if machine {
                        println!("{summary}");
                    } else if let Some(path) = summary["directory"].as_str() {
                        eprintln!("Unsigned candidate: {path}");
                    } else if summary["scope"] == "server" {
                        eprintln!("{} server tests passed", summary["tests"]);
                    } else {
                        eprintln!("{} reference tests passed", summary["tests"]);
                    }
                    ExitCode::SUCCESS
                }
                Err(report) => report.emit(machine, true),
            };
        }
        ["probe", file, "emit-resource"] if !machine => {
            let (name, source) = match read_source(file) {
                Ok(input) => input,
                Err(report) => return report.emit(false, true),
            };
            match aion_ir::emit_resource_module(&source) {
                Ok(code) => {
                    print!("{code}");
                    return ExitCode::SUCCESS;
                }
                Err(errors) => Report {
                    status: 1,
                    diagnostics: errors.into_iter().map(|d| diagnostic(&name, d)).collect(),
                },
            }
        }
        ["probe", dir, "--target", target, action @ ..] if !machine => {
            return match project::probe(Path::new(dir), target, action) {
                Ok(_) => ExitCode::SUCCESS,
                Err(report) => report.emit(false, true),
            };
        }
        [cmd @ ("check" | "lock"), rest @ ..] => {
            let locked = rest.contains(&"--locked");
            let mut files = rest.iter().filter(|s| !s.starts_with('-'));
            match files.next() {
                Some(path)
                    if rest.len()
                        == 1 + usize::from(machine)
                            + usize::from(!semantic)
                            + usize::from(locked)
                        && files.next().is_none() =>
                {
                    if *cmd == "lock" || Path::new(path).is_dir() {
                        if !semantic || (*cmd == "lock" && locked) {
                            usage()
                        } else {
                            project::run(Path::new(path), *cmd == "lock", locked)
                                .unwrap_or_else(|error| error)
                        }
                    } else if locked {
                        usage()
                    } else {
                        check(path, semantic)
                    }
                }
                _ => usage(),
            }
        }
        ["new", _, "--template", _]
        | [
            "build" | "run" | "dev" | "test" | "fmt" | "lint" | "package" | "doctor" | "targets"
            | "add" | "publish" | "explain" | "fuzz" | "remove" | "update" | "tree" | "vendor",
            ..,
        ] => Report::fail(
            3,
            "NOT_IMPLEMENTED",
            None,
            concat!("Unavailable in ", env!("CARGO_PKG_VERSION")),
            "See milestones M1–M11 in AION/plano/29_ROADMAP.md",
        ),
        _ => usage(),
    };
    report.emit(machine, semantic)
}
