use serde_json::Value;
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

struct Project(PathBuf);
impl Project {
    fn new() -> Self {
        static ID: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "aion-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn run(&self, args: &[&str], status: i32) -> Output {
        let out = Command::new(env!("CARGO_BIN_EXE_aion"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(status), "{args:?}: {out:?}");
        out
    }
    fn check(&self, name: &str, status: i32) -> Value {
        let out = self.run(&["check", name, "--json"], status);
        assert!(out.stderr.is_empty());
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(v["scope"], "semantic");
        assert_eq!(v["schema_version"], "1.1");
        v
    }
}
impl Drop for Project {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn create_check_and_preserve_user_work() {
    let p = Project::new();
    p.run(&["new", "hello", "--template", "cli"], 0);
    assert_eq!(
        p.check("hello/src/main.aion", 0)["diagnostics"],
        serde_json::json!([])
    );
    let path = p.0.join("hello/src/main.aion");
    fs::write(&path, "edited").unwrap();
    p.run(&["new", "hello"], 2);
    assert_eq!(fs::read_to_string(path).unwrap(), "edited");
    p.run(&["new", "my-cli"], 0);
    p.check("my-cli/src/main.aion", 0);
    for name in ["../outside", "let", "fn", "hello/world", "123"] {
        p.run(&["new", name], 2);
    }
    p.run(&["new", "app", "--template", "web"], 3);
    assert!(!p.0.join("app").exists());
}

#[test]
fn versioned_static_check_and_related_location() {
    let p = Project::new();
    let path = p.0.join("sample.aion");
    fs::write(
        &path,
        include_str!("../../../tests/compile-fail/duplicate.aion"),
    )
    .unwrap();
    let report = p.check("sample.aion", 1);
    let err = &report["diagnostics"][0];
    assert_eq!(err["code"], "E-RESOLVE-002");
    assert_eq!(err["range"]["start"]["line"], 4);
    assert_eq!(err["related"][0]["start"]["line"], 3);
    let out = p.run(&["check", "--syntax-only", "sample.aion", "--json"], 0);
    let legacy: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(legacy["scope"], "syntax");
    assert_eq!(legacy["schema_version"], "1.0");
    fs::write(&path, include_str!("../../../tests/compile-pass/cart.aion")).unwrap();
    p.check("sample.aion", 0);
    p.run(&["check", "sample.aion", "--syntax-only"], 1);
    p.run(&["check", "--json", "--json", "sample.aion"], 2);
}

#[test]
fn locations_and_repeatability() {
    let p = Project::new();
    for (source, code) in [
        (
            include_str!("../../../tests/compile-fail/semicolon.aion"),
            "E-PARSE-001",
        ),
        (
            include_str!("../../../tests/compile-fail/character.aion"),
            "E-LEX-001",
        ),
    ] {
        fs::write(p.0.join("bad.aion"), source).unwrap();
        let out = p.check("bad.aion", 1);
        let err = &out["diagnostics"][0];
        assert_eq!(err["code"], code);
        assert_eq!(err["file"], "bad.aion");
        if code == "E-PARSE-001" {
            assert_eq!(
                err["range"]["start"],
                serde_json::json!({"line":4,"column":5})
            );
        }
        let args = ["check", "bad.aion", "--json"];
        assert_eq!(p.run(&args, 1).stdout, p.run(&args, 1).stdout);
        let human = p.run(&["check", "bad.aion"], 1);
        assert!(human.stdout.is_empty());
        assert!(String::from_utf8(human.stderr).unwrap().contains(code));
    }
}

#[test]
fn usage_limits_and_io() {
    let p = Project::new();
    assert_eq!(
        p.check("missing.aion", 3)["diagnostics"][0]["code"],
        "E-IO-001"
    );
    fs::write(p.0.join("x"), [255]).unwrap();
    assert_eq!(p.check("x", 1)["diagnostics"][0]["code"], "E-LEX-003");
    fs::write(p.0.join("x"), vec![b' '; 1_048_577]).unwrap();
    p.check("x", 4);
    for (cmd, status) in [("build", 3), ("check", 2)] {
        let out = p.run(&[cmd, "--json"], status);
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(v["diagnostics"].as_array().unwrap().len(), 1);
    }
}
