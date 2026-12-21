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
fn workflow_plan_covers_every_scope_and_preserves_independent_reviews() {
    use serde_json::json;

    let p = Project::new();
    let flags = ["--ui", "--database", "--infrastructure", "--public-docs"];
    for mask in 0..16 {
        let mut args = vec!["workflow", "plan"];
        for (i, flag) in flags.iter().enumerate() {
            if mask & (1 << i) != 0 {
                args.push(flag);
            }
        }
        let output = p.run(&args, 0);
        assert!(output.stderr.is_empty());
        args[2..].reverse();
        assert_eq!(output.stdout, p.run(&args, 0).stdout);
        let plan: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(plan["schema_version"], "1.0");
        assert_eq!(plan["scope"], "workflow.plan");
        assert_eq!(plan["planning_only"], true);
        assert_eq!(plan["permissions"], json!([]));
        assert_eq!(
            plan["signals"],
            json!({
                "ui": mask & 1 != 0,
                "database": mask & 2 != 0,
                "infrastructure": mask & 4 != 0,
                "public_docs": mask & 8 != 0,
            })
        );

        let roles = plan["roles"].as_array().unwrap();
        let expected: [(&str, bool, &[&str]); 9] = [
            ("analyst", true, &[]),
            ("architect", true, &["analyst"]),
            ("ux_designer", mask & 1 != 0, &["architect"]),
            ("database_specialist", mask & 2 != 0, &["architect"]),
            (
                "developer",
                true,
                &["architect", "ux_designer", "database_specialist"],
            ),
            ("devops", mask & 4 != 0, &["developer"]),
            ("technical_writer", mask & 8 != 0, &["developer"]),
            (
                "qa",
                true,
                &["developer", "ux_designer", "database_specialist"],
            ),
            (
                "security_release",
                true,
                &["qa", "devops", "technical_writer"],
            ),
        ];
        assert_eq!(roles.len(), expected.len());
        let mut prior = Vec::new();
        for (role, (id, selected, deps)) in roles.iter().zip(expected) {
            assert_eq!(role["role"], id);
            assert_eq!(role["selected"], selected, "{mask}: {id}");
            assert!(!role["reason"].as_str().unwrap().is_empty());
            for key in ["deliverables", "gates"] {
                let items = role[key].as_array().unwrap();
                assert_eq!(items.is_empty(), !selected);
                assert!(items.iter().all(|v| !v.as_str().unwrap().is_empty()));
            }
            let required: Vec<_> = deps
                .iter()
                .copied()
                .filter(|dep| selected && prior.contains(dep))
                .collect();
            assert_eq!(role["depends_on"], json!(required), "{mask}: {id}");
            if selected {
                prior.push(id);
            }
        }
    }
    assert_eq!(fs::read_dir(&p.0).unwrap().count(), 0);
}

#[test]
fn workflow_rejects_invalid_inputs_without_echoing_them_or_returning_a_plan() {
    let p = Project::new();
    for args in [
        &["workflow"][..],
        &["workflow", "run"],
        &["workflow", "plan", "--ui", "--ui"],
        &["workflow", "plan", "--database", "--deploy"],
        &["workflow", "plan", "--json"],
        &["workflow", "plan", "private-input"],
    ] {
        let out = p.run(args, 2);
        assert!(out.stderr.is_empty());
        assert!(!String::from_utf8_lossy(&out.stdout).contains("private-input"));
        let error: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(error["scope"], "workflow.plan");
        assert_eq!(error["schema_version"], "1.0");
        assert_eq!(error["diagnostics"][0]["code"], "E-USAGE-001");
        assert!(error.get("roles").is_none());
    }
}

#[test]
#[cfg(any(windows, unix))]
fn workflow_invalid_unicode_keeps_the_json_error_contract() {
    #[cfg(windows)]
    let invalid = {
        use std::os::windows::ffi::OsStringExt;
        std::ffi::OsString::from_wide(&[0xd800])
    };
    #[cfg(unix)]
    let invalid = {
        use std::os::unix::ffi::OsStringExt;
        std::ffi::OsString::from_vec(vec![0xff])
    };
    let out = Command::new(env!("CARGO_BIN_EXE_aion"))
        .args(["workflow", "plan"])
        .arg(invalid)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stderr.is_empty());
    let error: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(error["scope"], "workflow.plan");
    assert_eq!(error["diagnostics"][0]["code"], "E-USAGE-001");
}

impl Project {
    fn workflow(&self, args: &[&str], status: i32, code: &str) -> Value {
        let path = self.0.join("run/workflow.json");
        let before = fs::read(&path).ok();
        let out = self.run(&[&["workflow"][..], args].concat(), status);
        assert!(out.stderr.is_empty());
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(v["schema_version"], "1.5");
        assert_eq!(v["scope"], "workflow.state");
        if status == 0 {
            assert_eq!(out.stdout, fs::read(path).unwrap());
            assert_eq!(v["manual_only"], true);
            assert_eq!(v["permissions"], serde_json::json!([]));
            assert_eq!(v["revision"], v["history"].as_array().unwrap().len());
        } else {
            assert_eq!(before, fs::read(path).ok());
            assert_eq!(v["diagnostics"][0]["code"], code);
            assert!(!v.to_string().contains("private-input"));
            assert!(v.get("roles").is_none());
        }
        v
    }

    fn workflow_report(&self) -> Value {
        let path = self.0.join("run/workflow.json");
        let before = fs::read(&path).unwrap();
        let out = self.run(&["workflow", "report", "run"], 0);
        assert!(out.stderr.is_empty());
        assert_eq!(before, fs::read(path).unwrap());
        let report: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(report["scope"], "workflow.report");
        assert_eq!(report["schema_version"], "1.0");
        assert_eq!(report["manual_only"], true);
        assert_eq!(report["permissions"], serde_json::json!([]));
        assert!(report.get("history").is_none());
        report
    }

    fn transition(&self, role: &str, to: &str, revision: usize, status: i32, code: &str) -> Value {
        let revision = revision.to_string();
        let mut args = vec!["transition", "run", role, to, "--revision", &revision];
        if to == "passed" {
            args.extend(["--evidence", "1=report"]);
            if matches!(
                role,
                "analyst" | "devops" | "technical_writer" | "qa" | "security_release"
            ) {
                args.extend(["--evidence", "2=report"]);
            }
        }
        self.workflow(&args, status, code)
    }

    fn retry(&self, role: &str, revision: usize, status: i32, code: &str) -> Value {
        self.workflow(
            &["retry", "run", role, "--revision", &revision.to_string()],
            status,
            code,
        )
    }

    fn control(&self, command: &str, revision: usize, status: i32, code: &str) -> Value {
        self.workflow(
            &[command, "run", "--revision", &revision.to_string()],
            status,
            code,
        )
    }
}

#[test]
fn workflow_replays_manual_transitions_and_respects_all_selected_dependencies() {
    let p = Project::new();
    let init = p.workflow(
        &[
            "init",
            "run",
            "--ui",
            "--database",
            "--infrastructure",
            "--public-docs",
        ],
        0,
        "",
    );
    assert_eq!(init["revision"], 0);
    assert_eq!(init["evidence_required_from_revision"], 1);
    assert!(
        init["roles"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["state"] == "pending")
    );
    let mut revision = 0;
    let mut change = |role: &str, to: &str, allowed: bool| {
        if allowed {
            let after = p.transition(role, to, revision, 0, "");
            revision += 1;
            assert_eq!(after["revision"], revision);
            let event = &after["history"][revision - 1];
            assert_eq!(event["role"], role);
            assert_eq!(event["to"], to);
            assert!(event.get("artifacts").is_none());
            if to == "passed" {
                let plan = init["roles"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|r| r["role"] == role)
                    .unwrap();
                assert_eq!(
                    event["evidence"].as_array().unwrap().len(),
                    plan["gates"].as_array().unwrap().len()
                );
            } else {
                assert!(event.get("evidence").is_none());
            }
        } else {
            p.transition(role, to, revision, 1, "E-WORKFLOW-TRANSITION");
        }
    };
    change("analyst", "passed", false);
    change("analyst", "running", true);
    change("analyst", "blocked", true);
    change("architect", "running", false);
    change("analyst", "passed", false);
    change("analyst", "running", true);
    change("analyst", "passed", true);
    change("analyst", "running", false);
    for role in [
        "architect",
        "database_specialist",
        "ux_designer",
        "developer",
        "qa",
        "technical_writer",
        "devops",
        "security_release",
    ] {
        change(role, "running", true);
        match role {
            "database_specialist" | "ux_designer" => change("developer", "running", false),
            "technical_writer" | "devops" => change("security_release", "running", false),
            _ => {}
        }
        change(role, "passed", true);
    }
    let status = p.workflow(&["status", "run"], 0, "");
    assert_eq!(status["revision"], 20);
    assert!(
        status["roles"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["state"] == "passed")
    );
    assert_eq!(
        status["history"][2],
        serde_json::json!({
            "role":"analyst", "revision":3, "from":"blocked", "to":"running"
        })
    );
}

#[test]
fn workflow_orders_evidence_by_gate_and_replays_it_exactly() {
    use serde_json::json;
    let id = "A".repeat(64);
    let first = format!("1={id}");
    let second = "2=9.a_B-c";
    let mut results = Vec::new();
    for (a, b) in [(first.as_str(), second), (second, first.as_str())] {
        let p = Project::new();
        p.workflow(&["init", "run"], 0, "");
        p.transition("analyst", "running", 0, 0, "");
        let after = p.workflow(
            &[
                "transition",
                "run",
                "analyst",
                "passed",
                "--revision",
                "1",
                "--evidence",
                a,
                "--evidence",
                b,
            ],
            0,
            "",
        );
        assert_eq!(
            after["history"][1]["evidence"],
            json!([
                {"gate": 1, "reference": id},
                {"gate": 2, "reference": "9.a_B-c"},
            ])
        );
        assert_eq!(p.workflow(&["status", "run"], 0, ""), after);
        results.push(fs::read(p.0.join("run/workflow.json")).unwrap());
    }
    assert_eq!(results[0], results[1]);
}

#[test]
fn workflow_rejects_invalid_evidence_without_changing_committed_or_staged_data() {
    let p = Project::new();
    p.workflow(&["init", "run"], 0, "");
    p.transition("analyst", "running", 0, 0, "");
    let stage = p.0.join("run/workflow.tmp");
    fs::write(&stage, "partial").unwrap();
    let reject = |to: &str, args: &[&str]| {
        let mut command = vec!["transition", "run", "analyst", to, "--revision", "1"];
        command.extend_from_slice(args);
        p.workflow(&command, 2, "E-USAGE-001");
        assert_eq!(fs::read(&stage).unwrap(), b"partial");
    };
    for to in ["running", "blocked", "failed"] {
        reject(to, &["--evidence", "1=private-input"]);
    }
    for args in [
        &[][..],
        &["--evidence", "1=a"],
        &["--evidence", "1=a", "--evidence"],
        &["--evidence", "1=a", "--other", "2=b"],
        &[
            "--evidence",
            "1=a",
            "--evidence",
            "2=b",
            "--evidence",
            "3=c",
        ],
    ] {
        reject("passed", args);
    }
    for bad in [
        "1=b",
        "3=b",
        "0=b",
        "02=b",
        "+2=b",
        "-2=b",
        "18446744073709551616=b",
        "b",
        "=b",
        "2=",
        "2==b",
        "2=.a",
        "2=private-input/a",
        "2=https://host",
        "2=..\\file",
        "2=a b",
        "2=aé",
        &format!("2={}", "x".repeat(65)),
    ] {
        reject("passed", &["--evidence", "1=a", "--evidence", bad]);
    }
    p.transition("analyst", "passed", 0, 1, "E-WORKFLOW-REVISION");
    assert_eq!(fs::read(&stage).unwrap(), b"partial");
}

#[test]
fn workflow_rejects_inconsistent_evidence_and_cutoffs_during_replay() {
    use serde_json::json;
    let p = Project::new();
    p.workflow(&["init", "run"], 0, "");
    p.transition("analyst", "running", 0, 0, "");
    p.transition("analyst", "passed", 1, 0, "");
    let good = p.transition("architect", "running", 2, 0, "");
    let reject = |bad: &Value| {
        fs::write(p.0.join("run/workflow.json"), format!("{bad}\n")).unwrap();
        p.workflow(&["status", "run"], 1, "E-WORKFLOW-STATE");
        p.transition("architect", "passed", 3, 1, "E-WORKFLOW-STATE");
    };
    for cutoff in [json!(0), json!(3), json!(4), json!("1"), Value::Null] {
        let mut bad = good.clone();
        bad["evidence_required_from_revision"] = cutoff;
        reject(&bad);
    }
    let mut bad = good.clone();
    bad.as_object_mut()
        .unwrap()
        .remove("evidence_required_from_revision");
    reject(&bad);
    bad["schema_version"] = json!("1.0");
    reject(&bad);
    let mut bad = good.clone();
    bad["history"][1]
        .as_object_mut()
        .unwrap()
        .remove("evidence");
    reject(&bad);
    let mut bad = good.clone();
    bad["history"][0]["evidence"] = json!([]);
    reject(&bad);
    let a = json!({"gate": 1, "reference": "a"});
    let b = json!({"gate": 2, "reference": "b"});
    for evidence in [
        Value::Null,
        json!([]),
        json!([a]),
        json!([a, a]),
        json!([b, a]),
        json!([a, b, b]),
        json!([a, {"gate": 3, "reference": "b"}]),
        json!([a, {"gate": 2, "reference": "private-input/path"}]),
        json!([a, {"gate": 2, "reference": "b", "extra": true}]),
    ] {
        let mut bad = good.clone();
        bad["history"][1]["evidence"] = evidence;
        reject(&bad);
    }
}

#[test]
fn workflow_orders_sparse_artifacts_independently_of_gate_evidence() {
    use serde_json::json;
    let id = "A".repeat(64);
    let first = format!("1={id}");
    let mut results = Vec::new();
    for (a, b) in [(first.as_str(), "3=9.a_B-c"), ("3=9.a_B-c", first.as_str())] {
        let p = Project::new();
        p.workflow(&["init", "run"], 0, "");
        p.transition("analyst", "running", 0, 0, "");
        let passed = p.workflow(
            &[
                "transition",
                "run",
                "analyst",
                "passed",
                "--revision",
                "1",
                "--artifact",
                a,
                "--evidence",
                "2=decisions",
                "--artifact",
                b,
                "--evidence",
                "1=review",
            ],
            0,
            "",
        );
        assert_eq!(
            passed["history"][1],
            json!({
                "revision":2, "role":"analyst", "from":"running", "to":"passed",
                "evidence":[{"gate":1, "reference":"review"}, {"gate":2, "reference":"decisions"}],
                "artifacts":[{"deliverable":1, "reference":id}, {"deliverable":3, "reference":"9.a_B-c"}],
            })
        );
        results.push(fs::read(p.0.join("run/workflow.json")).unwrap());
        assert_eq!(p.workflow(&["status", "run"], 0, ""), passed);
        let canceled = p.control("cancel", 2, 0, "");
        assert_eq!(canceled["history"][1], passed["history"][1]);
        assert_eq!(p.workflow(&["status", "run"], 0, ""), canceled);
    }
    assert_eq!(results[0], results[1]);
}

#[test]
fn workflow_rejects_invalid_artifacts_and_requires_all_evidence_before_writing() {
    let p = Project::new();
    p.workflow(&["init", "run"], 0, "");
    p.transition("analyst", "running", 0, 0, "");
    let stage = p.0.join("run/workflow.tmp");
    fs::write(&stage, "partial").unwrap();
    let reject = |extra: &[&str]| {
        let mut args = vec![
            "transition",
            "run",
            "analyst",
            "passed",
            "--revision",
            "1",
            "--evidence",
            "1=a",
        ];
        args.extend_from_slice(extra);
        p.workflow(&args, 2, "E-USAGE-001");
    };
    reject(&["--artifact", "2=private-input"]);
    reject(&["--evidence", "2=b", "--artifact"]);
    reject(&[
        "--evidence",
        "2=b",
        "--artifact",
        "1=x",
        "--artifact",
        "1=y",
    ]);
    for bad in [
        "0=a",
        "01=a",
        "+1=a",
        "4=a",
        "18446744073709551616=a",
        "1",
        "1=",
        "1==a",
        "1=.a",
        "1=private-input/a",
        "1=https://host",
        "1=a b",
        "1=aé",
        &format!("1={}", "x".repeat(65)),
    ] {
        reject(&["--evidence", "2=b", "--artifact", bad]);
    }
    for to in ["running", "blocked", "failed"] {
        p.workflow(
            &[
                "transition",
                "run",
                "analyst",
                to,
                "--revision",
                "1",
                "--artifact",
                "1=private-input",
            ],
            2,
            "E-USAGE-001",
        );
    }
    for command in ["pause", "resume", "cancel"] {
        p.workflow(
            &[command, "run", "--revision", "1", "--artifact", "1=x"],
            2,
            "E-USAGE-001",
        );
    }
    p.workflow(
        &[
            "retry",
            "run",
            "analyst",
            "--revision",
            "1",
            "--artifact",
            "1=x",
        ],
        2,
        "E-USAGE-001",
    );
    assert_eq!(fs::read(stage).unwrap(), b"partial");
}

fn legacy_workflow(mut snapshot: Value, version: &str) -> Value {
    snapshot["schema_version"] = serde_json::json!(version);
    if matches!(version, "1.3" | "1.4") {
        return snapshot;
    }
    snapshot.as_object_mut().unwrap().remove("workflow_state");
    if version == "1.2" {
        return snapshot;
    }
    snapshot
        .as_object_mut()
        .unwrap()
        .remove("max_attempts_per_role");
    for role in snapshot["roles"].as_array_mut().unwrap() {
        role.as_object_mut().unwrap().remove("attempts");
    }
    if version == "1.0" {
        snapshot
            .as_object_mut()
            .unwrap()
            .remove("evidence_required_from_revision");
        for event in snapshot["history"].as_array_mut().unwrap() {
            event.as_object_mut().unwrap().remove("evidence");
        }
    }
    snapshot
}

#[test]
fn workflow_report_joins_the_plan_with_passes_and_sparse_references_after_retry() {
    use serde_json::json;
    let p = Project::new();
    let init = p.workflow(&["init", "run", "--ui"], 0, "");
    let initial = p.workflow_report();
    assert_eq!(initial["revision"], 0);
    assert_eq!(initial["workflow_state"], "active");
    let roles = initial["roles"].as_array().unwrap();
    assert_eq!(roles.len(), 9);
    for (role, plan) in roles.iter().zip(init["roles"].as_array().unwrap()) {
        for key in ["role", "selected", "state", "attempts"] {
            assert_eq!(role[key], plan[key]);
        }
        assert_eq!(role.get("passed_revision"), Some(&Value::Null));
        for key in ["gates", "deliverables"] {
            let items: Vec<_> = plan[key]
                .as_array()
                .unwrap()
                .iter()
                .enumerate()
                .map(|(i, text)| json!({"index": i + 1, "description": text, "reference": null}))
                .collect();
            assert_eq!(role[key], json!(items));
        }
    }

    p.transition("analyst", "running", 0, 0, "");
    p.transition("analyst", "failed", 1, 0, "");
    p.retry("analyst", 2, 0, "");
    p.workflow(
        &[
            "transition",
            "run",
            "analyst",
            "passed",
            "--revision",
            "3",
            "--artifact",
            "3=questions",
            "--evidence",
            "2=decisions",
            "--artifact",
            "1=cases",
            "--evidence",
            "1=review",
        ],
        0,
        "",
    );
    p.transition("architect", "running", 4, 0, "");
    p.transition("architect", "passed", 5, 0, "");
    p.control("pause", 6, 0, "");
    let paused = p.workflow_report();
    assert_eq!(paused["state_schema_version"], "1.5");
    assert_eq!(paused["revision"], 7);
    assert_eq!(paused["workflow_state"], "paused");
    let analyst = &paused["roles"][0];
    assert_eq!(analyst["state"], "passed");
    assert_eq!(analyst["attempts"], 2);
    assert_eq!(analyst["passed_revision"], 4);
    assert_eq!(analyst["gates"][0]["reference"], "review");
    assert_eq!(analyst["gates"][1]["reference"], "decisions");
    assert_eq!(analyst["deliverables"][0]["reference"], "cases");
    assert_eq!(
        analyst["deliverables"][1].get("reference"),
        Some(&Value::Null)
    );
    assert_eq!(analyst["deliverables"][2]["reference"], "questions");
    let architect = &paused["roles"][1];
    assert_eq!(architect["passed_revision"], 6);
    assert_eq!(architect["gates"][0]["reference"], "report");
    assert_eq!(architect["deliverables"], roles[1]["deliverables"]);
    assert_eq!(paused["roles"][2], roles[2]);
}

#[test]
fn workflow_report_reads_legacy_attempts_and_distinguishes_passes_without_evidence() {
    use serde_json::json;
    let p = Project::new();
    p.workflow(&["init", "run"], 0, "");
    p.transition("analyst", "running", 0, 0, "");
    p.transition("analyst", "passed", 1, 0, "");
    let running = p.transition("architect", "running", 2, 0, "");
    let path = p.0.join("run/workflow.json");
    for version in ["1.4", "1.3", "1.2", "1.1", "1.0"] {
        let legacy = legacy_workflow(running.clone(), version);
        fs::write(&path, format!("{legacy}\n")).unwrap();
        let report = p.workflow_report();
        assert_eq!(report["state_schema_version"], version);
        assert_eq!(report["workflow_state"], "active");
        let roles = &report["roles"];
        assert_eq!(roles[0]["attempts"], 1);
        assert_eq!(roles[0]["passed_revision"], 2);
        let evidence = if version == "1.0" {
            Value::Null
        } else {
            json!("report")
        };
        assert_eq!(roles[0]["gates"][0].get("reference"), Some(&evidence));
        assert_eq!(roles[1]["state"], "running");
        assert_eq!(roles[1]["attempts"], 1);
        assert_eq!(roles[1].get("passed_revision"), Some(&Value::Null));
    }
    p.transition("architect", "passed", 3, 0, "");
    let upgraded = p.workflow_report();
    assert_eq!(upgraded["state_schema_version"], "1.5");
    assert_eq!(upgraded["roles"][0]["passed_revision"], 2);
    assert_eq!(
        upgraded["roles"][0]["gates"][0].get("reference"),
        Some(&Value::Null)
    );
    assert_eq!(upgraded["roles"][1]["gates"][0]["reference"], "report");
}

#[test]
#[cfg(any(target_os = "linux", windows))]
fn mcp_workflow_report_matches_cli_without_upgrading_any_state_version() {
    use std::{io::Write, process::Stdio};
    let p = Project::new();
    p.workflow(&["init", "run"], 0, "");
    p.transition("analyst", "running", 0, 0, "");
    let passed = p.transition("analyst", "passed", 1, 0, "");
    let dir = p.0.join("run");
    let path = dir.join("workflow.json");
    fs::remove_file(dir.join("workflow.lock")).unwrap();
    let request = serde_json::json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": {"name": "workflow.report", "_meta": {
            "io.modelcontextprotocol/protocolVersion": "2026-07-28",
            "io.modelcontextprotocol/clientCapabilities": {}
        }}
    });
    for version in ["1.0", "1.1", "1.2", "1.3", "1.4", "1.5"] {
        let snapshot = if version == "1.5" {
            passed.clone()
        } else {
            legacy_workflow(passed.clone(), version)
        };
        let bytes = format!("{snapshot}\n");
        fs::write(&path, &bytes).unwrap();
        let expected = p.workflow_report();
        let mut child = Command::new(env!("CARGO_BIN_EXE_aion"))
            .args(["mcp", "serve", "--transport", "stdio", "--workflow"])
            .arg(&dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        writeln!(child.stdin.take().unwrap(), "{request}").unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success() && out.stderr.is_empty());
        let reply: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(reply["result"]["structuredContent"], expected);
        assert_eq!(reply["result"]["content"][0]["text"], expected.to_string());
        assert_eq!(fs::read(&path).unwrap(), bytes.as_bytes());
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    }
}

#[test]
fn workflow_report_is_deterministic_and_reads_only_the_committed_canceled_snapshot() {
    let p = Project::new();
    p.workflow(&["init", "run"], 0, "");
    p.transition("analyst", "running", 0, 0, "");
    let canceled = legacy_workflow(p.control("cancel", 1, 0, ""), "1.4");
    let dir = p.0.join("run");
    fs::write(dir.join("workflow.json"), format!("{canceled}\n")).unwrap();
    fs::remove_file(dir.join("workflow.lock")).unwrap();
    fs::write(dir.join("workflow.tmp"), b"partial").unwrap();
    let report = p.workflow_report();
    assert_eq!(report["state_schema_version"], "1.4");
    assert_eq!(report["revision"], 2);
    assert_eq!(report["workflow_state"], "canceled");
    assert_eq!(report["roles"][0]["state"], "running");
    let repeated = p.run(&["workflow", "report", "run"], 0);
    assert_eq!(repeated.stdout, format!("{report}\n").as_bytes());
    assert_eq!(fs::read(dir.join("workflow.tmp")).unwrap(), b"partial");
    assert_eq!(fs::read_dir(dir).unwrap().count(), 2);
}

#[test]
fn workflow_report_rejects_bad_arguments_missing_storage_and_inconsistent_history() {
    let p = Project::new();
    let reject = |args: &[&str], status, code: &str| {
        let out = p.run(&[&["workflow", "report"][..], args].concat(), status);
        assert!(out.stderr.is_empty());
        assert!(!String::from_utf8_lossy(&out.stdout).contains("private-input"));
        let error: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(error["scope"], "workflow.report");
        assert_eq!(error["schema_version"], "1.0");
        assert_eq!(error["diagnostics"][0]["code"], code);
        assert!(error.get("roles").is_none());
    };
    reject(&[], 2, "E-USAGE-001");
    reject(&["private-input", "--revision", "0"], 2, "E-USAGE-001");
    reject(&["private-input"], 3, "E-WORKFLOW-IO");
    assert_eq!(fs::read_dir(&p.0).unwrap().count(), 0);
    p.workflow(&["init", "run"], 0, "");
    p.transition("analyst", "running", 0, 0, "");
    let mut bad = p.transition("analyst", "passed", 1, 0, "");
    bad["history"][1]["evidence"][1]["gate"] = serde_json::json!(1);
    let path = p.0.join("run/workflow.json");
    let bytes = format!("{bad}\n").into_bytes();
    fs::write(&path, &bytes).unwrap();
    reject(&["run"], 1, "E-WORKFLOW-STATE");
    assert_eq!(fs::read(path).unwrap(), bytes);
}

#[test]
fn workflow_artifacts_upgrade_legacy_passes_only_on_commit_and_respect_controls() {
    use serde_json::json;
    let p = Project::new();
    p.workflow(&["init", "run"], 0, "");
    p.transition("analyst", "running", 0, 0, "");
    p.transition("analyst", "passed", 1, 0, "");
    let running = p.transition("architect", "running", 2, 0, "");
    let path = p.0.join("run/workflow.json");
    let pass = |revision, artifact, status, code| {
        p.workflow(
            &[
                "transition",
                "run",
                "architect",
                "passed",
                "--revision",
                revision,
                "--evidence",
                "1=review",
                "--artifact",
                artifact,
            ],
            status,
            code,
        )
    };
    for version in ["1.0", "1.1", "1.2", "1.3", "1.4"] {
        let legacy = legacy_workflow(running.clone(), version);
        let bytes = format!("{legacy}\n").into_bytes();
        fs::write(&path, &bytes).unwrap();
        assert_eq!(p.run(&["workflow", "status", "run"], 0).stdout, bytes);
        pass("2", "2=contract", 1, "E-WORKFLOW-REVISION");
        pass("3", "3=out-of-range", 2, "E-USAGE-001");
        assert_eq!(fs::read(&path).unwrap(), bytes);
        let passed = pass("3", "2=contract", 0, "");
        assert_eq!(
            passed["evidence_required_from_revision"],
            if version == "1.0" { 4 } else { 1 }
        );
        assert_eq!(
            &passed["history"].as_array().unwrap()[..3],
            legacy["history"].as_array().unwrap()
        );
        assert_eq!(
            passed["history"][3]["artifacts"],
            json!([{"deliverable":2,"reference":"contract"}])
        );
        assert_eq!(p.workflow(&["status", "run"], 0, ""), passed);
    }
    fs::write(&path, format!("{running}\n")).unwrap();
    p.control("pause", 3, 0, "");
    pass("4", "2=contract", 1, "E-WORKFLOW-PAUSED");
    let canceled = legacy_workflow(p.control("cancel", 4, 0, ""), "1.4");
    let bytes = format!("{canceled}\n").into_bytes();
    fs::write(&path, &bytes).unwrap();
    assert_eq!(p.run(&["workflow", "status", "run"], 0).stdout, bytes);
    pass("5", "2=contract", 1, "E-WORKFLOW-CANCELED");
    assert_eq!(fs::read(path).unwrap(), bytes);
}

#[test]
fn workflow_replay_rejects_malformed_or_misplaced_artifact_references() {
    use serde_json::json;
    let p = Project::new();
    p.workflow(&["init", "run"], 0, "");
    p.transition("analyst", "running", 0, 0, "");
    let mut good = p.transition("analyst", "passed", 1, 0, "");
    let a = json!({"deliverable":1, "reference":"cases"});
    let b = json!({"deliverable":3, "reference":"questions"});
    good["history"][1]["artifacts"] = json!([a, b]);
    let path = p.0.join("run/workflow.json");
    fs::write(&path, format!("{good}\n")).unwrap();
    let paused = p.control("pause", 2, 0, "");
    let reject = |bad: Value| {
        fs::write(&path, format!("{bad}\n")).unwrap();
        p.workflow(&["status", "run"], 1, "E-WORKFLOW-STATE");
        p.control("cancel", 2, 1, "E-WORKFLOW-STATE");
    };
    for version in ["1.0", "1.1", "1.2", "1.3", "1.4"] {
        reject(legacy_workflow(good.clone(), version));
    }
    for artifacts in [
        Value::Null,
        json!([]),
        a.clone(),
        json!([a, a]),
        json!([b, a]),
        json!([{"deliverable":0, "reference":"cases"}]),
        json!([{"deliverable":4, "reference":"cases"}]),
        json!([{"deliverable":"1", "reference":"cases"}]),
        json!([{"deliverable":1, "reference":"private-input/path"}]),
        json!([{"deliverable":1, "reference":""}]),
        json!([{"deliverable":1}]),
        json!([{"deliverable":1, "reference":"cases", "extra":true}]),
    ] {
        let mut bad = good.clone();
        bad["history"][1]["artifacts"] = artifacts;
        reject(bad);
    }
    for index in [0, 2] {
        let mut bad = paused.clone();
        bad["history"][index]["artifacts"] = json!([a]);
        reject(bad);
    }
    let mut bad = paused;
    bad["history"][1]
        .as_object_mut()
        .unwrap()
        .remove("evidence");
    reject(bad.clone());
    bad["evidence_required_from_revision"] = json!(3);
    reject(bad);
}

#[test]
fn workflow_upgrades_legacy_snapshots_only_on_successful_mutation() {
    let p = Project::new();
    p.workflow(&["init", "run"], 0, "");
    p.transition("analyst", "running", 0, 0, "");
    let legacy = legacy_workflow(p.transition("analyst", "passed", 1, 0, ""), "1.0");
    let path = p.0.join("run/workflow.json");
    let store_legacy = |snapshot: &Value| {
        let bytes = format!("{snapshot}\n").into_bytes();
        fs::write(&path, &bytes).unwrap();
        assert_eq!(p.run(&["workflow", "status", "run"], 0).stdout, bytes);
        assert_eq!(fs::read(&path).unwrap(), bytes);
    };
    store_legacy(&legacy);
    p.transition("architect", "running", 1, 1, "E-WORKFLOW-REVISION");
    p.transition("developer", "running", 2, 1, "E-WORKFLOW-TRANSITION");
    let running = p.transition("architect", "running", 2, 0, "");
    assert_eq!(running["evidence_required_from_revision"], 3);
    assert_eq!(running["history"][1], legacy["history"][1]);
    let passed = p.transition("architect", "passed", 3, 0, "");
    assert_eq!(passed["evidence_required_from_revision"], 3);
    assert_eq!(p.workflow(&["status", "run"], 0, ""), passed);

    // Also exercise the first upgrade at a pass boundary.
    store_legacy(&legacy_workflow(running, "1.0"));
    p.workflow(
        &[
            "transition",
            "run",
            "architect",
            "passed",
            "--revision",
            "3",
        ],
        2,
        "E-USAGE-001",
    );
    let upgraded = p.transition("architect", "passed", 3, 0, "");
    assert_eq!(upgraded["evidence_required_from_revision"], 4);
    assert_eq!(upgraded["history"], passed["history"]);
    assert_eq!(p.workflow(&["status", "run"], 0, ""), upgraded);
}

#[test]
fn workflow_requires_explicit_retry_and_keeps_dependencies_and_gates() {
    let p = Project::new();
    let init = p.workflow(&["init", "run"], 0, "");
    assert_eq!(init["roles"][2]["state"], "skipped");
    assert_eq!(init["max_attempts_per_role"], 3);
    assert!(
        init["roles"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["attempts"] == 0)
    );
    for role in ["analyst", "ux_designer"] {
        p.retry(role, 0, 1, "E-WORKFLOW-TRANSITION");
    }
    p.workflow(
        &[
            "transition",
            "run",
            "ux_designer",
            "running",
            "--revision",
            "0",
        ],
        1,
        "E-WORKFLOW-TRANSITION",
    );
    for (i, role) in ["analyst", "architect", "developer"].iter().enumerate() {
        p.transition(role, "running", 2 * i, 0, "");
        let to = if *role == "developer" {
            "failed"
        } else {
            "passed"
        };
        p.transition(role, to, 2 * i + 1, 0, "");
    }
    for role in ["developer", "qa"] {
        p.workflow(
            &["transition", "run", role, "running", "--revision", "6"],
            1,
            "E-WORKFLOW-TRANSITION",
        );
    }
    p.retry("developer", 5, 1, "E-WORKFLOW-REVISION");
    p.retry("architect", 6, 1, "E-WORKFLOW-TRANSITION");
    let failed = p.workflow(&["status", "run"], 0, "");
    let retried = p.retry("developer", 6, 0, "");
    assert_eq!(retried["roles"][4]["attempts"], 2);
    assert_eq!(
        &retried["history"].as_array().unwrap()[..6],
        failed["history"].as_array().unwrap()
    );
    assert_eq!(
        retried["history"][6],
        serde_json::json!({
            "role": "developer", "revision": 7, "from": "failed", "to": "running"
        })
    );
    p.retry("developer", 7, 1, "E-WORKFLOW-TRANSITION");
    p.transition("qa", "running", 7, 1, "E-WORKFLOW-TRANSITION");
    p.workflow(
        &[
            "transition",
            "run",
            "developer",
            "passed",
            "--revision",
            "7",
        ],
        2,
        "E-USAGE-001",
    );
    let passed = p.transition("developer", "passed", 7, 0, "");
    assert_eq!(passed["history"][7]["evidence"][0]["reference"], "report");
    p.transition("qa", "running", 8, 0, "");
    p.transition("qa", "failed", 9, 0, "");
    let status = p.retry("qa", 10, 0, "");
    assert_eq!(status["roles"][7]["attempts"], 2);
    assert_eq!(status["roles"][4]["attempts"], 2);
}

#[test]
fn workflow_limits_attempts_without_charging_for_resumes() {
    let p = Project::new();
    p.workflow(&["init", "run"], 0, "");
    p.transition("analyst", "running", 0, 0, "");
    for i in 0..3 {
        let revision = 4 * i + 1;
        p.transition("analyst", "blocked", revision, 0, "");
        p.retry("analyst", revision + 1, 1, "E-WORKFLOW-TRANSITION");
        let resumed = p.transition("analyst", "running", revision + 1, 0, "");
        assert_eq!(resumed["roles"][0]["attempts"], i + 1);
        p.transition("analyst", "failed", revision + 2, 0, "");
        if i < 2 {
            p.retry("analyst", revision + 3, 0, "");
        }
    }
    let stage = p.0.join("run/workflow.tmp");
    fs::write(&stage, "untouched").unwrap();
    p.retry("analyst", 12, 1, "E-WORKFLOW-ATTEMPTS");
    p.transition("analyst", "running", 12, 1, "E-WORKFLOW-TRANSITION");
    p.transition("architect", "running", 12, 1, "E-WORKFLOW-TRANSITION");
    assert_eq!(fs::read_to_string(stage).unwrap(), "untouched");
    let status = p.workflow(&["status", "run"], 0, "");
    assert_eq!(status["roles"][0]["state"], "failed");
    assert_eq!(status["roles"][0]["attempts"], 3);
}

#[test]
fn workflow_retries_failed_legacy_roles_and_preserves_the_evidence_boundary() {
    let p = Project::new();
    p.workflow(&["init", "run"], 0, "");
    p.transition("analyst", "running", 0, 0, "");
    p.transition("analyst", "passed", 1, 0, "");
    p.transition("architect", "running", 2, 0, "");
    let failed = p.transition("architect", "failed", 3, 0, "");
    let path = p.0.join("run/workflow.json");
    for (version, cutoff) in [("1.0", 5), ("1.1", 1), ("1.2", 1)] {
        let legacy = legacy_workflow(failed.clone(), version);
        let bytes = format!("{legacy}\n").into_bytes();
        fs::write(&path, &bytes).unwrap();
        assert_eq!(p.run(&["workflow", "status", "run"], 0).stdout, bytes);
        assert_eq!(fs::read(&path).unwrap(), bytes);
        p.retry("architect", 3, 1, "E-WORKFLOW-REVISION");
        p.retry("analyst", 4, 1, "E-WORKFLOW-TRANSITION");
        let upgraded = p.retry("architect", 4, 0, "");
        assert_eq!(upgraded["evidence_required_from_revision"], cutoff);
        assert_eq!(
            &upgraded["history"].as_array().unwrap()[..4],
            legacy["history"].as_array().unwrap()
        );
        assert_eq!(upgraded["roles"][0]["attempts"], 1);
        assert_eq!(upgraded["roles"][1]["attempts"], 2);
        let passed = p.transition("architect", "passed", 5, 0, "");
        assert_eq!(passed["history"][5]["evidence"][0]["reference"], "report");
        assert_eq!(p.workflow(&["status", "run"], 0, ""), passed);
    }
}

#[test]
fn workflow_rejects_inconsistent_or_excess_retries_on_replay() {
    use serde_json::json;
    let p = Project::new();
    p.workflow(&["init", "run"], 0, "");
    p.transition("analyst", "running", 0, 0, "");
    p.transition("analyst", "failed", 1, 0, "");
    p.retry("analyst", 2, 0, "");
    p.transition("analyst", "failed", 3, 0, "");
    p.retry("analyst", 4, 0, "");
    let failed = p.transition("analyst", "failed", 5, 0, "");
    let reject = |bad: Value| {
        fs::write(p.0.join("run/workflow.json"), format!("{bad}\n")).unwrap();
        p.workflow(&["status", "run"], 1, "E-WORKFLOW-STATE");
        p.retry("analyst", 6, 1, "E-WORKFLOW-STATE");
    };
    for version in ["1.0", "1.1"] {
        reject(legacy_workflow(failed.clone(), version));
    }
    for (field, value) in [
        ("/roles/0/attempts", json!(2)),
        ("/max_attempts_per_role", json!(4)),
        ("/history/2/from", json!("blocked")),
        ("/evidence_required_from_revision", json!(4)),
    ] {
        let mut bad = failed.clone();
        *bad.pointer_mut(field).unwrap() = value;
        reject(bad);
    }
    let mut bad = failed;
    bad["revision"] = json!(7);
    bad["roles"][0]["attempts"] = json!(4);
    bad["roles"][0]["state"] = json!("running");
    bad["history"].as_array_mut().unwrap().push(json!({
        "role": "analyst", "revision": 7, "from": "failed", "to": "running"
    }));
    reject(bad);
}

#[test]
fn workflow_pause_freezes_all_roles_until_resume() {
    use serde_json::json;
    let p = Project::new();
    let init = p.workflow(&["init", "run", "--ui", "--database"], 0, "");
    assert_eq!(init["workflow_state"], "active");
    p.control("resume", 0, 1, "E-WORKFLOW-CONTROL");
    p.transition("analyst", "running", 0, 0, "");
    p.transition("analyst", "passed", 1, 0, "");
    p.transition("architect", "running", 2, 0, "");
    p.transition("architect", "passed", 3, 0, "");
    p.transition("ux_designer", "running", 4, 0, "");
    p.transition("ux_designer", "failed", 5, 0, "");
    let active = p.transition("database_specialist", "running", 6, 0, "");
    let paused = p.control("pause", 7, 0, "");
    assert_eq!(paused["workflow_state"], "paused");
    assert_eq!(paused["roles"], active["roles"]);
    assert_eq!(
        paused["history"][7],
        json!({"control":"pause","revision":8})
    );
    assert_eq!(p.workflow(&["status", "run"], 0, ""), paused);

    let stage = p.0.join("run/workflow.tmp");
    fs::write(&stage, b"partial").unwrap();
    p.control("resume", 7, 1, "E-WORKFLOW-REVISION");
    p.control("pause", 8, 1, "E-WORKFLOW-CONTROL");
    p.transition("database_specialist", "passed", 8, 1, "E-WORKFLOW-PAUSED");
    p.retry("ux_designer", 8, 1, "E-WORKFLOW-PAUSED");
    assert_eq!(fs::read(&stage).unwrap(), b"partial");
    let resumed = p.control("resume", 8, 0, "");
    assert!(!stage.exists());
    assert_eq!(resumed["workflow_state"], "active");
    assert_eq!(resumed["roles"], active["roles"]);
    assert_eq!(
        resumed["history"][8],
        json!({"control":"resume","revision":9})
    );
    assert_eq!(
        &resumed["history"].as_array().unwrap()[..7],
        active["history"].as_array().unwrap()
    );
    p.transition("database_specialist", "passed", 9, 0, "");
    let retried = p.retry("ux_designer", 10, 0, "");
    assert_eq!(retried["roles"][2]["attempts"], 2);
    assert_eq!(p.workflow(&["status", "run"], 0, ""), retried);
}

#[test]
fn workflow_pause_upgrades_legacy_history_only_on_commit() {
    let p = Project::new();
    p.workflow(&["init", "run"], 0, "");
    p.transition("analyst", "running", 0, 0, "");
    p.transition("analyst", "passed", 1, 0, "");
    p.transition("architect", "running", 2, 0, "");
    let failed = p.transition("architect", "failed", 3, 0, "");
    let retried = p.retry("architect", 4, 0, "");
    let path = p.0.join("run/workflow.json");
    for (version, state, cutoff) in [
        ("1.0", &failed, 5),
        ("1.1", &failed, 1),
        ("1.2", &retried, 1),
    ] {
        let legacy = legacy_workflow(state.clone(), version);
        let revision = legacy["history"].as_array().unwrap().len();
        let bytes = format!("{legacy}\n").into_bytes();
        fs::write(&path, &bytes).unwrap();
        assert_eq!(p.run(&["workflow", "status", "run"], 0).stdout, bytes);
        assert_eq!(fs::read(&path).unwrap(), bytes);
        p.control("resume", revision, 1, "E-WORKFLOW-CONTROL");
        p.control("pause", revision - 1, 1, "E-WORKFLOW-REVISION");
        let paused = p.control("pause", revision, 0, "");
        assert_eq!(paused["evidence_required_from_revision"], cutoff);
        assert_eq!(paused["roles"], state["roles"]);
        assert_eq!(
            &paused["history"].as_array().unwrap()[..revision],
            legacy["history"].as_array().unwrap()
        );
        p.control("resume", revision + 1, 0, "");
        if revision == 4 {
            p.retry("architect", 6, 0, "");
        }
        let passed = p.transition("architect", "passed", 7, 0, "");
        assert_eq!(passed["history"][7]["evidence"][0]["reference"], "report");
        assert_eq!(p.workflow(&["status", "run"], 0, ""), passed);
    }
}

#[test]
fn workflow_replay_rejects_invalid_controls_and_role_changes_during_pause() {
    use serde_json::json;
    let p = Project::new();
    p.workflow(&["init", "run"], 0, "");
    let paused = p.control("pause", 0, 0, "");
    let resumed = p.control("resume", 1, 0, "");
    let running = p.transition("analyst", "running", 2, 0, "");
    let reject = |bad: Value| {
        fs::write(p.0.join("run/workflow.json"), format!("{bad}\n")).unwrap();
        p.workflow(&["status", "run"], 1, "E-WORKFLOW-STATE");
        p.control("resume", 1, 1, "E-WORKFLOW-STATE");
    };
    for version in ["1.0", "1.1", "1.2"] {
        reject(legacy_workflow(resumed.clone(), version));
    }
    for (field, value) in [
        ("/workflow_state", json!("paused")),
        ("/history/0/control", json!("resume")),
        ("/history/0/control", json!("unknown")),
        ("/history/1/control", json!("pause")),
        ("/history/1/revision", json!(3)),
        ("/evidence_required_from_revision", json!(2)),
    ] {
        let mut bad = resumed.clone();
        *bad.pointer_mut(field).unwrap() = value;
        reject(bad);
    }
    let mut mixed = paused;
    mixed["history"][0]["role"] = json!("analyst");
    reject(mixed);
    // Same final state and valid revision numbers, but the role started before resume.
    let mut bad = running;
    bad["history"].as_array_mut().unwrap().swap(1, 2);
    bad["history"][1]["revision"] = json!(2);
    bad["history"][2]["revision"] = json!(3);
    reject(bad);
}

#[test]
fn workflow_cancel_preserves_the_record_and_refuses_all_later_changes() {
    use serde_json::json;
    for pause in [false, true] {
        let p = Project::new();
        p.workflow(&["init", "run", "--ui", "--database"], 0, "");
        p.transition("analyst", "running", 0, 0, "");
        p.transition("analyst", "passed", 1, 0, "");
        p.transition("architect", "running", 2, 0, "");
        p.transition("architect", "passed", 3, 0, "");
        p.transition("ux_designer", "running", 4, 0, "");
        p.transition("ux_designer", "failed", 5, 0, "");
        p.retry("ux_designer", 6, 0, "");
        p.transition("ux_designer", "failed", 7, 0, "");
        let active = p.transition("database_specialist", "running", 8, 0, "");
        let (mut expected, revision) = if pause {
            (p.control("pause", 9, 0, ""), 10)
        } else {
            (active, 9)
        };
        let stage = p.0.join("run/workflow.tmp");
        fs::write(&stage, b"partial").unwrap();
        p.control("cancel", revision - 1, 1, "E-WORKFLOW-REVISION");
        assert_eq!(fs::read(&stage).unwrap(), b"partial");
        let canceled = p.control("cancel", revision, 0, "");
        assert!(!stage.exists());
        let last = revision + 1;
        expected["workflow_state"] = json!("canceled");
        expected["revision"] = json!(last);
        expected["history"].as_array_mut().unwrap().push(json!({
            "revision": last, "control": "cancel"
        }));
        assert_eq!(canceled, expected);

        fs::write(&stage, b"partial").unwrap();
        p.control("cancel", revision, 1, "E-WORKFLOW-REVISION");
        for command in ["pause", "resume", "cancel"] {
            p.control(command, last, 1, "E-WORKFLOW-CANCELED");
        }
        p.transition(
            "database_specialist",
            "passed",
            last,
            1,
            "E-WORKFLOW-CANCELED",
        );
        p.retry("ux_designer", last, 1, "E-WORKFLOW-CANCELED");
        assert_eq!(p.workflow(&["status", "run"], 0, ""), expected);
        assert_eq!(fs::read(&stage).unwrap(), b"partial");
    }
}

#[test]
fn workflow_cancel_upgrades_all_legacy_versions_on_commit() {
    let p = Project::new();
    p.workflow(&["init", "run"], 0, "");
    p.transition("analyst", "running", 0, 0, "");
    p.transition("analyst", "passed", 1, 0, "");
    p.transition("architect", "running", 2, 0, "");
    let failed = p.transition("architect", "failed", 3, 0, "");
    let retried = p.retry("architect", 4, 0, "");
    p.control("pause", 5, 0, "");
    p.control("resume", 6, 0, "");
    let paused = p.control("pause", 7, 0, "");
    let path = p.0.join("run/workflow.json");
    for (version, state, cutoff) in [
        ("1.0", &failed, 5),
        ("1.1", &failed, 1),
        ("1.2", &retried, 1),
        ("1.3", &paused, 1),
        ("1.4", &paused, 1),
    ] {
        let legacy = legacy_workflow(state.clone(), version);
        let revision = legacy["history"].as_array().unwrap().len();
        let bytes = format!("{legacy}\n").into_bytes();
        fs::write(&path, &bytes).unwrap();
        assert_eq!(p.run(&["workflow", "status", "run"], 0).stdout, bytes);
        assert_eq!(fs::read(&path).unwrap(), bytes);
        p.control("cancel", revision - 1, 1, "E-WORKFLOW-REVISION");
        let canceled = p.control("cancel", revision, 0, "");
        assert_eq!(canceled["workflow_state"], "canceled");
        assert_eq!(canceled["evidence_required_from_revision"], cutoff);
        assert_eq!(canceled["roles"], state["roles"]);
        assert_eq!(
            &canceled["history"].as_array().unwrap()[..revision],
            legacy["history"].as_array().unwrap()
        );
        assert_eq!(p.workflow(&["status", "run"], 0, ""), canceled);
    }
}

#[test]
fn workflow_replay_rejects_invalid_cancellation_and_events_after_cancel() {
    use serde_json::json;
    let p = Project::new();
    let init = p.workflow(&["init", "run"], 0, "");
    p.transition("analyst", "running", 0, 0, "");
    p.transition("analyst", "failed", 1, 0, "");
    p.retry("analyst", 2, 0, "");
    p.control("pause", 3, 0, "");
    p.control("resume", 4, 0, "");
    let canceled = p.control("cancel", 5, 0, "");
    let reject = |bad: Value| {
        fs::write(p.0.join("run/workflow.json"), format!("{bad}\n")).unwrap();
        p.workflow(&["status", "run"], 1, "E-WORKFLOW-STATE");
        p.control("cancel", 6, 1, "E-WORKFLOW-STATE");
    };
    reject(legacy_workflow(canceled.clone(), "1.3"));
    let mut invented = init;
    invented["workflow_state"] = json!("canceled");
    reject(invented);
    let mut mixed = canceled.clone();
    mixed["history"][5]["role"] = json!("analyst");
    reject(mixed);
    let mut wrong = canceled.clone();
    wrong["workflow_state"] = json!("active");
    reject(wrong);
    // Move cancellation before a start, retry, pause or resume. Keep revisions canonical.
    for index in [0, 2, 3, 4] {
        let mut bad = canceled.clone();
        let events = bad["history"].as_array_mut().unwrap();
        events[index..].rotate_right(1);
        for (i, event) in events.iter_mut().enumerate() {
            event["revision"] = json!(i + 1);
        }
        reject(bad);
    }
    let mut repeated = canceled;
    repeated["revision"] = json!(7);
    repeated["history"].as_array_mut().unwrap().push(json!({
        "control": "cancel", "revision": 7
    }));
    reject(repeated);
}

#[test]
fn workflow_rejects_bad_arguments_and_existing_destinations() {
    let p = Project::new();
    for args in [
        &["init"][..],
        &["init", "--ui"],
        &["init", "run", "--ui", "--ui"],
        &["init", "run", "--private-input"],
        &["status", "run", "--json"],
        &["pause", "run"],
        &["pause", "run", "--revision", "00"],
        &["resume", "run", "private-input", "--revision", "0"],
        &["resume", "run", "--revision", "0", "--evidence", "1=report"],
        &["cancel", "run"],
        &["cancel", "run", "--revision", "00"],
        &["cancel", "run", "analyst", "--revision", "0"],
        &["cancel", "run", "--revision", "0", "--evidence", "1=report"],
        &[
            "transition",
            "run",
            "private-input",
            "running",
            "--revision",
            "0",
        ],
        &["transition", "run", "analyst", "pending", "--revision", "0"],
        &["transition", "run", "analyst", "running"],
        &["retry", "run", "analyst"],
        &["retry", "run", "private-input", "--revision", "0"],
        &["retry", "run", "analyst", "--revision", "00"],
        &[
            "retry",
            "run",
            "analyst",
            "--revision",
            "0",
            "--evidence",
            "1=report",
        ],
    ] {
        p.workflow(args, 2, "E-USAGE-001");
    }
    for n in ["+0", "-1", "00", "257", "18446744073709551616"] {
        p.workflow(
            &["transition", "run", "analyst", "running", "--revision", n],
            2,
            "E-USAGE-001",
        );
    }
    p.workflow(&["status", "run"], 3, "E-WORKFLOW-IO");
    assert_eq!(fs::read_dir(&p.0).unwrap().count(), 0);
    p.workflow(&["init", "run"], 0, "");
    p.workflow(&["init", "run", "--ui"], 3, "E-WORKFLOW-IO");
}

#[test]
fn workflow_rejects_malformed_inconsistent_and_oversized_state() {
    let p = Project::new();
    let path = p.0.join("run/workflow.json");
    let init = p.workflow(&["init", "run"], 0, "");
    let transition = ["transition", "run", "analyst", "running", "--revision", "0"];
    let good = p.workflow(&transition, 0, "");
    let mut bad = vec![
        "{".to_owned(),
        " ".repeat(65_537),
        format!("{{\"revision\":0,{}\n", &init.to_string()[1..]),
    ];
    for pointer in [
        "/schema_version",
        "/roles/0/state",
        "/permissions",
        "/signals/ui",
        "/history/0/from",
        "/history/0/to",
        "/roles/1/depends_on",
        "/revision",
    ] {
        let mut altered = good.clone();
        *altered.pointer_mut(pointer).unwrap() = serde_json::json!("private-input");
        bad.push(format!("{altered}\n"));
    }
    let mut bypass = good.clone();
    bypass["roles"][0]["state"] = serde_json::json!("pending");
    bypass["roles"][1]["state"] = serde_json::json!("running");
    bypass["history"][0]["role"] = serde_json::json!("architect");
    bad.push(format!("{bypass}\n"));
    for bytes in bad {
        fs::write(&path, bytes).unwrap();
        p.workflow(&["status", "run"], 1, "E-WORKFLOW-STATE");
        p.workflow(&transition, 1, "E-WORKFLOW-STATE");
        assert!(!p.0.join("run/workflow.tmp").exists());
    }
}

#[test]
fn workflow_honors_the_history_limit() {
    use serde_json::json;
    let p = Project::new();
    let mut full = p.workflow(&["init", "run"], 0, "");
    for revision in 1..=256 {
        let to = if revision % 2 == 1 {
            "running"
        } else {
            "blocked"
        };
        let from = full["roles"][0]["state"].take();
        full["history"].as_array_mut().unwrap().push(json!({
            "revision": revision, "role": "analyst", "from": from, "to": to,
        }));
        full["roles"][0]["state"] = json!(to);
    }
    full["revision"] = json!(256);
    full["roles"][0]["attempts"] = json!(1);
    fs::write(p.0.join("run/workflow.json"), format!("{full}\n")).unwrap();
    p.workflow(&["status", "run"], 0, "");
    p.workflow(
        &[
            "transition",
            "run",
            "analyst",
            "running",
            "--revision",
            "256",
        ],
        1,
        "E-WORKFLOW-LIMIT",
    );
}

#[test]
fn workflow_pause_reserves_space_for_resume_or_cancel() {
    use serde_json::json;
    let p = Project::new();
    let path = p.0.join("run/workflow.json");
    let mut active = p.workflow(&["init", "run"], 0, "");
    active["history"] = (1..=254)
        .map(|revision| {
            let control = if revision % 2 == 1 { "pause" } else { "resume" };
            json!({"control":control,"revision":revision})
        })
        .collect();
    active["revision"] = json!(254);
    let bytes = format!("{active}\n");
    fs::write(&path, &bytes).unwrap();
    p.control("pause", 254, 0, "");
    let full = p.control("resume", 255, 0, "");
    assert_eq!(p.workflow(&["status", "run"], 0, ""), full);
    p.control("pause", 256, 1, "E-WORKFLOW-LIMIT");
    p.control("cancel", 256, 1, "E-WORKFLOW-LIMIT");

    for pause in [false, true] {
        fs::write(&path, &bytes).unwrap();
        if pause {
            p.control("pause", 254, 0, "");
        } else {
            p.transition("analyst", "running", 254, 0, "");
        }
        let canceled = p.control("cancel", 255, 0, "");
        assert_eq!(canceled["revision"], 256);
        assert_eq!(canceled["workflow_state"], "canceled");
        assert_eq!(p.workflow(&["status", "run"], 0, ""), canceled);
        p.control("cancel", 256, 1, "E-WORKFLOW-CANCELED");
    }

    fs::write(&path, &bytes).unwrap();
    let mut bad = p.transition("analyst", "running", 254, 0, "");
    p.control("pause", 255, 1, "E-WORKFLOW-LIMIT");
    bad["workflow_state"] = json!("paused");
    bad["revision"] = json!(256);
    bad["history"]
        .as_array_mut()
        .unwrap()
        .push(json!({"revision":256,"control":"pause"}));
    fs::write(&path, format!("{bad}\n")).unwrap();
    p.workflow(&["status", "run"], 1, "E-WORKFLOW-STATE");
}

#[test]
fn workflow_recovers_interrupted_writes_only_under_lock_and_after_validation() {
    let p = Project::new();
    let init = p.workflow(&["init", "run"], 0, "");
    let tmp = p.0.join("run/workflow.tmp");
    let lock = fs::File::options()
        .read(true)
        .write(true)
        .open(p.0.join("run/workflow.lock"))
        .unwrap();
    lock.try_lock().unwrap();
    fs::write(&tmp, b"partial").unwrap();
    let args = ["transition", "run", "analyst", "running", "--revision", "0"];
    p.workflow(&args, 1, "E-WORKFLOW-BUSY");
    p.control("pause", 0, 1, "E-WORKFLOW-BUSY");
    p.control("cancel", 0, 1, "E-WORKFLOW-BUSY");
    assert_eq!(p.workflow(&["status", "run"], 0, ""), init);
    drop(lock);
    p.workflow(
        &["transition", "run", "analyst", "running", "--revision", "1"],
        1,
        "E-WORKFLOW-REVISION",
    );
    assert_eq!(fs::read(&tmp).unwrap(), b"partial");
    p.workflow(&args, 0, "");
    assert!(!tmp.exists());
    p.workflow(&args, 1, "E-WORKFLOW-REVISION");
    fs::create_dir(&tmp).unwrap();
    p.transition("analyst", "passed", 1, 3, "E-WORKFLOW-IO");
    assert!(tmp.is_dir());
}

#[test]
fn workflow_allows_one_writer_per_revision() {
    let p = Project::new();
    p.workflow(&["init", "run"], 0, "");
    let children: Vec<_> = (0..6)
        .map(|index| {
            let args = match index % 3 {
                0 => &["workflow", "pause", "run", "--revision", "0"][..],
                1 => &["workflow", "cancel", "run", "--revision", "0"][..],
                _ => &[
                    "workflow",
                    "transition",
                    "run",
                    "analyst",
                    "running",
                    "--revision",
                    "0",
                ],
            };
            Command::new(env!("CARGO_BIN_EXE_aion"))
                .current_dir(&p.0)
                .args(args)
                .stdout(std::process::Stdio::piped())
                .spawn()
                .unwrap()
        })
        .collect();
    let mut committed = 0;
    for child in children {
        let out = child.wait_with_output().unwrap();
        let response: Value = serde_json::from_slice(&out.stdout).unwrap();
        if out.status.success() {
            committed += 1;
        } else {
            assert_eq!(out.status.code(), Some(1));
            assert!(matches!(
                response["diagnostics"][0]["code"].as_str(),
                Some("E-WORKFLOW-BUSY" | "E-WORKFLOW-REVISION")
            ));
        }
    }
    assert_eq!(committed, 1);
    assert_eq!(p.workflow(&["status", "run"], 0, "")["revision"], 1);
}

#[cfg(unix)]
#[test]
fn workflow_rejects_links_in_reserved_paths() {
    use std::os::unix::fs::symlink;
    let p = Project::new();
    p.workflow(&["init", "run"], 0, "");
    symlink("run", p.0.join("link")).unwrap();
    p.workflow(&["status", "link/."], 3, "E-WORKFLOW-IO");
    let outside = p.0.join("outside");
    fs::write(&outside, b"untouched").unwrap();
    for file in ["workflow.tmp", "workflow.json", "workflow.lock"] {
        let path = p.0.join("run").join(file);
        let saved = path.with_extension("saved");
        if path.exists() {
            fs::rename(&path, &saved).unwrap();
        }
        symlink(&outside, &path).unwrap();
        p.workflow(
            &["transition", "run", "analyst", "running", "--revision", "0"],
            3,
            "E-WORKFLOW-IO",
        );
        assert!(path.is_symlink());
        fs::remove_file(&path).unwrap();
        if saved.exists() {
            fs::rename(saved, path).unwrap();
        }
    }
    assert_eq!(fs::read(outside).unwrap(), b"untouched");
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
fn audit_is_locked_read_only_and_rejects_unsupported_inputs() {
    let p = Project::new();
    p.run(&["new", "api", "--template", "server"], 0);
    let args = ["audit", "api", "--json"];
    let error = |status| {
        serde_json::from_slice::<Value>(&p.run(&args,status).stdout).unwrap()["diagnostics"][0]["code"].clone()
    };
    assert_eq!(error(1), "E-LOCK-001");
    let lock = p.0.join("api/aion.lock");
    assert!(!lock.exists());
    p.run(&["lock", "api"], 0);
    let saved = fs::read(&lock).unwrap();
    let result = p.run(&args, 0);
    assert!(result.stderr.is_empty());
    assert_eq!(
        result.stdout,
        p.run(
            &["audit", "api", "--capabilities", "--dependencies", "--json"],
            0
        )
        .stdout
    );
    let data: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(data["capabilities"]["network_listen"], "127.0.0.1:8080");
    assert!(data["capabilities"]["worker_store"].is_null());
    assert!(data["capabilities"].get("metrics_listen").is_none());
    assert_eq!(data["packages"].as_array().unwrap().len(), 1);
    assert!(!p.0.join("api/out").exists());
    p.run(&["audit", "api", "--json", "--json"], 2);
    p.run(&["audit", "api", "--fix"], 2);
    p.run(&["new", "app"], 0);
    p.run(&["audit", "app"], 1);
    let manifest = p.0.join("api/aion.toml");
    let original = fs::read_to_string(&manifest).unwrap();
    fs::write(&manifest, original.replace("8080", "9000")).unwrap();
    assert_eq!(error(1), "E-LOCK-001");
    fs::write(&manifest, original.replace("127.0.0.1", "0.0.0.0")).unwrap();
    assert_eq!(error(1), "E-CAPABILITY-001");
    assert_eq!(saved, fs::read(lock).unwrap());
}

#[test]
fn cart_requires_locked_pricing_and_public_handlers() {
    let p = Project::new();
    p.run(&["new", "shop", "--template", "cart-server"], 0);
    p.run(&["lock", "shop"], 0);
    p.run(&["check", "shop", "--locked"], 0);
    for (file, old, new) in [
        ("src/main.aion", "pub fn quote", "fn quote"),
        ("src/main.aion", "import pricing::total;", ""),
        ("aion.toml", "cart = true", "cart = false"),
        ("aion.toml", "receipts", "../receipts"),
        ("aion.toml", "cart = true", ""),
        ("packages/pricing/src/lib.aion", "pub fn total", "fn total"),
    ] {
        let path = p.0.join("shop").join(file);
        let source = fs::read_to_string(&path).unwrap();
        fs::write(&path, source.replace(old, new)).unwrap();
        assert_ne!(p.check("shop", 1)["diagnostics"][0]["code"], "E-LOCK-001");
        fs::write(path, source).unwrap();
    }
    let path = p.0.join("shop/packages/pricing/src/lib.aion");
    fs::write(
        &path,
        fs::read_to_string(&path)
            .unwrap()
            .replace("quantity * cents", "quantity + cents"),
    )
    .unwrap();
    assert_eq!(p.check("shop", 1)["diagnostics"][0]["code"], "E-LOCK-001");
    p.run(&["audit", "shop", "--dependencies", "--json"], 1);
    p.run(&["check", "shop", "--locked"], 1);
}

#[test]
fn arm_server_targets_are_explicit_and_native_only() {
    let p = Project::new();
    for template in ["server", "cart-server"] {
        let dir = &format!("arm-{template}");
        p.run(
            &[
                "new",
                dir,
                "--template",
                template,
                "--target",
                "linux-arm64",
            ],
            0,
        );
        p.run(&["lock", dir], 0);
        p.run(&["check", dir, "--locked"], 0);
        let audit = p.run(&["audit", dir, "--json"], 0);
        assert_eq!(
            serde_json::from_slice::<Value>(&audit.stdout).unwrap()["target"],
            "linux-arm64"
        );
        let package = |arch, status| {
            p.run(
                &[
                    "package",
                    "oci",
                    dir,
                    "--product",
                    "server",
                    "--arch",
                    arch,
                    "--json",
                ],
                status,
            )
        };
        let mismatch = package("amd64", 1);
        assert_eq!(
            serde_json::from_slice::<Value>(&mismatch.stdout).unwrap()["diagnostics"][0]["code"],
            "E-TARGET-001"
        );
        package("riscv64", 2);
        if !cfg!(all(
            target_os = "linux",
            target_arch = "aarch64",
            target_env = "gnu"
        )) {
            let wrong_host = package("arm64", 1);
            assert_eq!(
                serde_json::from_slice::<Value>(&wrong_host.stdout).unwrap()["diagnostics"][0]["code"],
                "E-HOST-001"
            );
        }
    }
}

#[test]
fn metrics_listener_is_loopback_only_and_lock_covered() {
    let p = Project::new();
    p.run(&["new", "api", "--template", "server"], 0);
    p.run(&["lock", "api"], 0);
    let path = p.0.join("api/aion.toml");
    let lock = p.0.join("api/aion.lock");
    let source = fs::read_to_string(&path).unwrap();
    let old_lock = fs::read(&lock).unwrap();
    let configure =
        |value: &str| fs::write(&path, format!("{source}metrics_listen = {value}\n")).unwrap();
    for invalid in [
        "false",
        r#""0.0.0.0:9090""#,
        r#""127.0.0.2:9090""#,
        r#""127.0.0.1:0""#,
        r#""127.0.0.1:1023""#,
        r#""127.0.0.1:8080""#,
        r#""127.0.0.1:09090""#,
        r#""127.0.0.1:65536""#,
    ] {
        configure(invalid);
        assert_eq!(
            p.check("api", 1)["diagnostics"][0]["code"],
            "E-CAPABILITY-001"
        );
    }
    configure(r#""127.0.0.1:9090""#);
    assert_eq!(p.check("api", 1)["diagnostics"][0]["code"], "E-LOCK-001");
    assert_eq!(fs::read(&lock).unwrap(), old_lock);
    p.run(&["lock", "api"], 0);
    let audit: Value =
        serde_json::from_slice(&p.run(&["audit", "api", "--json"], 0).stdout).unwrap();
    assert_eq!(audit["capabilities"]["metrics_listen"], "127.0.0.1:9090");
    configure(r#""127.0.0.1:9091""#);
    assert_eq!(p.check("api", 1)["diagnostics"][0]["code"], "E-LOCK-001");
    fs::write(path, source).unwrap();
    fs::write(lock, old_lock).unwrap();
    p.run(&["check", "api", "--locked"], 0);
}

#[test]
fn kubernetes_packaging_requires_a_locked_pod_capability_and_fixed_port() {
    let p = Project::new();
    p.run(&["new", "api", "--template", "server"], 0);
    p.run(&["lock", "api"], 0);
    let package = [
        "package",
        "kubernetes",
        "api",
        "--product",
        "server",
        "--arch",
        "amd64",
        "--json",
    ];
    let diagnostics = || {
        serde_json::from_slice::<Value>(&p.run(&package, 1).stdout).unwrap()["diagnostics"][0]["code"].clone()
    };
    assert_eq!(diagnostics(), "E-CAPABILITY-001");
    let path = p.0.join("api/aion.toml");
    let source = fs::read_to_string(&path).unwrap();
    fs::write(&path, format!("{source}pod_ipv4 = true\n")).unwrap();
    assert_eq!(diagnostics(), "E-LOCK-001");
    p.run(&["lock", "api"], 0);
    let audit =
        serde_json::from_slice::<Value>(&p.run(&["audit", "api", "--json"], 0).stdout).unwrap();
    assert_eq!(audit["capabilities"]["pod_ipv4"], true);
    assert_eq!(audit["capabilities"]["network_listen"], "127.0.0.1:8080");
    for invalid in [
        format!("{source}pod_ipv4 = false\n"),
        format!("{}pod_ipv4 = true\n", source.replace(":8080", ":0")),
        format!("{}pod_ipv4 = true\n", source.replace(":8080", ":80")),
        format!(
            "{}pod_ipv4 = true\n",
            source.replace("127.0.0.1", "0.0.0.0")
        ),
    ] {
        fs::write(&path, invalid).unwrap();
        assert_eq!(
            p.check("api", 1)["diagnostics"][0]["code"],
            "E-CAPABILITY-001"
        );
    }
}

#[test]
fn server_template_requires_scoped_permissions_and_correct_probes() {
    let p = Project::new();
    p.run(&["new", "hello-api", "--template", "server"], 0);
    let dir = "hello-api";
    p.check(dir, 0);
    let package = [
        "package",
        "oci",
        dir,
        "--product",
        "server",
        "--arch",
        "amd64",
        "--json",
    ];
    let code = || {
        serde_json::from_slice::<Value>(&p.run(&package,1).stdout).unwrap()["diagnostics"][0]["code"].clone()
    };
    assert_eq!(code(), "E-LOCK-001");
    p.run(
        &[
            "package",
            "oci",
            dir,
            "--product",
            "server",
            "--arch",
            "arm64",
        ],
        1,
    );
    let args = ["test", dir, "--target", "linux-x86_64", "--json"];
    let diagnostic = || {
        serde_json::from_slice::<Value>(&p.run(&args, 1).stdout).unwrap()["diagnostics"][0]["code"]
            .clone()
    };
    assert_eq!(diagnostic(), "E-LOCK-001");
    p.run(&["lock", dir], 0);
    if !cfg!(all(
        target_os = "linux",
        target_arch = "x86_64",
        target_env = "gnu"
    )) {
        assert_eq!(diagnostic(), "E-HOST-001");
        assert_eq!(code(), "E-HOST-001");
    }
    p.run(&["test", dir, "--target", "wasm32-wasip1"], 1);
    assert!(!p.0.join(dir).join("out").exists());
    p.run(&["check", dir, "--locked"], 0);
    p.run(&["new", dir, "--template", "server"], 2);
    p.run(
        &[
            "build",
            dir,
            "--profile",
            "release",
            "--target",
            "linux-x86_64",
        ],
        1,
    );
    p.run(
        &[
            "build",
            dir,
            "--profile",
            "dev",
            "--target",
            "wasm32-wasip1",
        ],
        1,
    );
    let manifest = fs::read_to_string(p.0.join("hello-api/aion.toml")).unwrap();
    for (old, new, code) in [
        ("127.0.0.1", "0.0.0.0", "E-CAPABILITY-001"),
        ("8080", "65536", "E-CAPABILITY-001"),
        ("network_listen", "network_connect", "E-CAPABILITY-001"),
        ("linux-x86_64", "wasm32-wasip1", "E-SERVER-001"),
        ("/readyz", "/healthz", "E-SERVER-001"),
        ("/healthz", "/bad/path", "E-SERVER-001"),
        ("grace_ms = 2000", "grace_ms = 0", "E-SERVER-001"),
        (
            "max_connections = 32",
            "max_connections = 257",
            "E-SERVER-001",
        ),
    ] {
        p.put("hello-api/aion.toml", &manifest.replace(old, new));
        assert_eq!(p.check(dir, 1)["diagnostics"][0]["code"], code);
    }
    p.put(
        "hello-api/aion.toml",
        manifest.split("[capabilities").next().unwrap(),
    );
    assert_eq!(
        p.check(dir, 1)["diagnostics"][0]["code"],
        "E-CAPABILITY-001"
    );
    p.put("hello-api/aion.toml", &manifest);
    p.put(
        "hello-api/src/main.aion",
        "module hello_api; pub fn health()->i32{return 200;}",
    );
    assert_eq!(p.check(dir, 1)["diagnostics"][0]["code"], "E-SERVER-002");
    p.put(
        "hello-api/src/main.aion",
        "module hello_api; pub fn health()->bool{return false;}",
    );
    assert_eq!(p.check(dir, 1)["diagnostics"][0]["code"], "E-LOCK-001");
    assert!(!p.0.join("hello-api/out").exists());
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

const CART: &str = include_str!("../../../tests/projects/cart/aion.toml");
const MAIN: &str = include_str!("../../../tests/projects/cart/src/main.aion");
const LIB: &str = include_str!("../../../tests/projects/cart/packages/pricing/aion.toml");
const PRICE: &str = include_str!("../../../tests/projects/cart/packages/pricing/src/lib.aion");
const LOCK: &str = include_str!("../../../tests/projects/cart/aion.lock");

impl Project {
    fn put(&self, path: &str, data: &str) {
        let file = self.0.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, data).unwrap();
    }
    fn cart() -> Self {
        let p = Self::new();
        p.put("aion.toml", CART);
        p.put("src/main.aion", MAIN);
        p.put("packages/pricing/aion.toml", LIB);
        p.put("packages/pricing/src/lib.aion", PRICE);
        p
    }
    fn reject_project(&self, code: &str) {
        assert_eq!(self.check(".", 1)["diagnostics"][0]["code"], code);
    }
}

#[test]
fn frozen_graph_is_portable_and_read_only() {
    for ending in ["\n", "\r\n"] {
        let p = Project::cart();
        p.put(
            "src/main.aion",
            &MAIN.replace("\r\n", "\n").replace('\n', ending),
        );
        p.reject_project("E-LOCK-001");
        assert!(!p.0.join("aion.lock").exists());
        p.run(&["lock", ".", "--json"], 0);
        let lock = p.0.join("aion.lock");
        let expected = LOCK.replace("\r\n", "\n");
        assert_eq!(fs::read_to_string(&lock).unwrap(), expected);
        p.run(&["check", "--locked", "."], 0);
        p.put(
            "packages/pricing/src/lib.aion",
            &PRICE.replace("count * cents", "count + cents"),
        );
        p.reject_project("E-LOCK-001");
        assert_eq!(fs::read_to_string(&lock).unwrap(), expected);
        p.run(&["lock", "."], 0);
        p.check(".", 0);
        p.put("aion.lock", "{}");
        p.reject_project("E-LOCK-001");
    }
}
#[test]
fn no_dependencies_allow_unlocked_checks() {
    let p = Project::new();
    p.run(&["new", "my-app"], 0);
    p.check("my-app", 0);
    p.run(&["check", "my-app", "--locked"], 1);
    p.run(&["lock", "my-app"], 0);
    p.run(&["check", "my-app", "--locked"], 0);
    p.run(&["check", "my-app", "--syntax-only"], 2);
    p.run(&["lock", "my-app", "--locked"], 2);
}
#[test]
fn public_imports_keep_types_and_effects() {
    let p = Project::cart();
    for (source, code) in [
        (MAIN.replace("pricing", "other"), "E-IMPORT-001"),
        (MAIN.replace("::total", "::missing"), "E-IMPORT-002"),
        (MAIN.replace("3, 125", "true, 125"), "E-TYPE-001"),
        (MAIN.replace("3, 125", "3"), "E-CALL-001"),
        (MAIN.replace("pub fn main", "pub fn total"), "E-RESOLVE-002"),
        (MAIN.replace("module cart", "module wrong"), "E-PACKAGE-002"),
    ] {
        p.put("src/main.aion", &source);
        p.reject_project(code);
    }
    p.put("src/main.aion", MAIN);
    p.put(
        "packages/pricing/src/lib.aion",
        &PRICE.replace("pub fn", "fn"),
    );
    p.reject_project("E-IMPORT-002");
    p.put(
        "packages/pricing/src/lib.aion",
        &PRICE.replace("-> i32", "-> i32 effects [network]"),
    );
    let report = p.check(".", 1);
    let error = &report["diagnostics"][0];
    assert_eq!(error["code"], "E-EFFECT-001");
    assert_eq!(error["related"][0]["start"]["line"], 2);
    p.put(
        "src/main.aion",
        &MAIN.replace("-> i32", "-> i32 effects [network]"),
    );
    p.run(&["lock", "."], 0);
    assert_eq!(
        p.check("src/main.aion", 1)["diagnostics"][0]["code"],
        "E-IMPORT-001"
    );
}
#[test]
fn transitive_edges_are_checked_but_not_reexported() {
    let p = Project::cart();
    let edge = "\n[dependencies]\nbase = { path = \"packages/base\", version = \"0.1.0\" }\n";
    p.put("packages/pricing/aion.toml", &format!("{LIB}{edge}"));
    p.put(
        "packages/pricing/src/lib.aion",
        "module pricing; import base::mul; pub fn total(a:i32,b:i32)->i32{return mul(a,b);}",
    );
    let base = LIB.replace("pricing", "base");
    p.put("packages/base/aion.toml", &base);
    p.put(
        "packages/base/src/lib.aion",
        &PRICE.replace("pricing", "base").replace("total", "mul"),
    );
    p.run(&["lock", "."], 0);
    p.check(".", 0);
    p.put(
        "src/main.aion",
        &MAIN.replace("pricing", "base").replace("total", "mul"),
    );
    p.reject_project("E-IMPORT-001");
    p.put("src/main.aion", MAIN);
    p.put(
        "packages/base/aion.toml",
        &base.replace(", \"wasm32-wasip1\"", ""),
    );
    p.reject_project("E-IMPORT-003");
    p.put(
        "packages/base/aion.toml",
        &format!("{base}{}", edge.replace("base", "pricing")),
    );
    p.reject_project("E-PACKAGE-003");
}
#[test]
fn malformed_manifests_cannot_replace_the_lock() {
    let p = Project::cart();
    p.put("aion.lock", LOCK);
    for doc in [
        CART.replace("packages/", "../"),
        CART.replace("packages/", "https://"),
        CART.replace("packages/pricing", "packages/other"),
        CART.replace("0.1.0", "0.2.0"),
        CART.replace("src/main.aion", "../main.aion"),
        format!("unknown=true\n{CART}"),
        "[".into(),
    ] {
        p.put("aion.toml", &doc);
        p.reject_project("E-MANIFEST-001");
        p.run(&["lock", "."], 1);
        assert_eq!(fs::read_to_string(p.0.join("aion.lock")).unwrap(), LOCK);
    }
}
#[test]
fn profiles_restrict_effects_and_dependencies() {
    let p = Project::cart();
    let profile =
        |s: &str, v: &str| s.replace("[project]", &format!("[project]\nprofile = \"{v}\""));
    p.put("aion.toml", &profile(CART, "alloc"));
    p.reject_project("E-PROFILE-001");
    p.put("packages/pricing/aion.toml", &profile(LIB, "core"));
    p.run(&["lock", "."], 0);
    p.put(
        "packages/pricing/src/lib.aion",
        &PRICE.replace("-> i32", "-> i32 effects [network]"),
    );
    p.reject_project("E-PROFILE-002");
    p.put("packages/pricing/aion.toml", &profile(LIB, "unknown"));
    p.reject_project("E-MANIFEST-001");
}

#[test]
fn adapter_requires_a_declared_target_and_fresh_lock() {
    let p = Project::cart();
    let emit = ["probe", ".", "--target", "linux-x86_64", "emit"];
    assert!(p.run(&emit, 1).stdout.is_empty());
    p.run(&["lock", "."], 0);
    let code = String::from_utf8(p.run(&emit, 0).stdout).unwrap();
    assert!(code.contains("checked_mul"));
    assert_eq!(
        p.run(&["probe", ".", "--target", "linux-x86_64", "eval"], 0)
            .stdout,
        b"375\n"
    );
    p.run(&["probe", ".", "--target", "wasm32-wasip1", "emit"], 1);
    p.put("src/main.aion", &MAIN.replace("125", "150"));
    assert!(p.run(&emit, 1).stdout.is_empty());
}

#[test]
fn reject_server_only_import_before_emission() {
    let p = Project::cart();
    p.put("aion.toml", &CART.replace("linux-x86_64", "wasm32-wasip1"));
    p.put(
        "packages/pricing/aion.toml",
        &LIB.replace(", \"wasm32-wasip1\"", ""),
    );
    p.reject_project("E-IMPORT-003");
    let result = p.run(&["probe", ".", "--target", "wasm32-wasip1", "emit"], 1);
    assert!(result.stdout.is_empty());
    assert!(
        String::from_utf8(result.stderr)
            .unwrap()
            .contains("E-IMPORT-003")
    );
}

#[test]
fn rejection_guards_and_linker_limits() {
    let p = Project::cart();
    for (stmt, code) in [
        ("reject 3 with BAD;", "E-TYPE-001"),
        ("reject true with bad;", "E-PARSE-003"),
    ] {
        p.put(
            "src/main.aion",
            &MAIN.replace("return", &format!("{stmt} return")),
        );
        p.reject_project(code);
    }
    p.put(
        "src/main.aion",
        "module cart; pub fn main()->i32{return main();}",
    );
    p.run(&["lock", "."], 0);
    let result = p.run(&["probe", ".", "--target", "linux-x86_64", "emit"], 1);
    assert!(
        String::from_utf8(result.stderr)
            .unwrap()
            .contains("E-IR-LIMIT")
    );
}

#[test]
fn release_requires_a_locked_nonempty_passing_suite() {
    let p = Project::cart();
    let build = [
        "build",
        "--profile",
        "release",
        "--target",
        "linux-x86_64",
        "--json",
    ];
    p.run(&["lock", "."], 0);
    let rejected = |code: &str| {
        let out = p.run(&build, 1);
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(v["diagnostics"][0]["code"], code);
        assert!(!p.0.join("out").exists());
    };
    rejected("E-SUITE-001");
    for data in [
        "[]",
        "null",
        "[[]]",
        "[[true]]",
        "[[1,\"375\"]]",
        "[[\"376\"]]",
    ] {
        p.put("release-tests.json", data);
        rejected("E-LOCK-001");
        p.run(&["lock", "."], 0);
        rejected(if data.contains("376") {
            "E-TEST-001"
        } else {
            "E-SUITE-001"
        });
    }
    p.put("release-tests.json", "[[\"375\"]]");
    p.run(&["lock", "."], 0);
    p.run(&["test", ".", "--target", "linux-x86_64"], 0);
    p.run(
        &[
            "build",
            "--target",
            "linux-x86_64",
            "--profile",
            "release",
            "--skip-tests",
        ],
        2,
    );
    p.put(
        "packages/pricing/src/lib.aion",
        &PRICE.replace("count * cents", "count + cents"),
    );
    rejected("E-LOCK-001");
    p.run(&["lock", "."], 0);
    rejected("E-TEST-001");
}

#[cfg(unix)]
#[test]
fn release_refuses_a_redirected_output_tree() {
    let p = Project::cart();
    let elsewhere = Project::new();
    std::os::unix::fs::symlink(&elsewhere.0, p.0.join("out")).unwrap();
    p.put("release-tests.json", "[[\"375\"]]");
    p.run(&["lock", "."], 0);
    if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        p.run(
            &[
                "build",
                ".",
                "--target",
                "linux-x86_64",
                "--profile",
                "release",
            ],
            3,
        );
        assert_eq!(fs::read_dir(&elsewhere.0).unwrap().count(), 0);
    }
}

#[cfg(unix)]
#[test]
fn reject_linked_inputs_and_lock_destination() {
    use std::os::unix::fs::symlink;
    let p = Project::cart();
    let other = Project::cart();
    symlink(other.0.join("aion.toml"), p.0.join("aion.lock")).unwrap();
    p.run(&["lock", "."], 3);
    assert_eq!(fs::read_to_string(other.0.join("aion.toml")).unwrap(), CART);
    let file = p.0.join("src/main.aion");
    fs::remove_file(&file).unwrap();
    symlink(other.0.join("src/main.aion"), file).unwrap();
    assert_eq!(p.check(".", 3)["diagnostics"][0]["file"], "src/main.aion");
}

#[test]
fn resource_emission_is_checked_before_writing() {
    let p = Project::new();
    let args = ["probe", "module.aion", "emit-resource"];
    p.put(
        "module.aion",
        include_str!("../../../tests/resources/cleanup.aion"),
    );
    let code = p.run(&args, 0).stdout;
    assert_eq!(code, p.run(&args, 0).stdout);
    assert!(
        String::from_utf8(code)
            .unwrap()
            .contains("pub struct Resource<T>(pub T)")
    );
    for (src, error) in [
        (
            "fn f(a:Resource)->Resource{let b=a; return a;}",
            "E-OWN-001",
        ),
        ("fn f(a:&Resource)->Resource{return a;}", "E-OWN-003"),
        ("fn f()->i32 effects [network]{return 1;}", "E-RESOURCE-001"),
        (
            "fn f()->bool{return g();} fn g()->bool{return f();}",
            "E-RESOURCE-001",
        ),
        ("import other::f; fn g()->bool{return f();}", "E-IMPORT-001"),
        ("fn f()->i32{return 1;} #", "E-LEX-001"),
    ] {
        p.put("module.aion", &format!("module host; {src}"));
        let out = p.run(&args, 1);
        assert!(out.stdout.is_empty());
        assert!(String::from_utf8(out.stderr).unwrap().contains(error));
    }
}

#[test]
fn resource_emission_limits_expansion() {
    let p = Project::new();
    let args = ["probe", "module.aion", "emit-resource"];
    let mut src = String::from("module host; fn f0()->i32{return 1;}");
    for i in 0..12 {
        src.push_str(&format!("fn f{}()->i32{{return f{i}()+f{i}();}}", i + 1));
    }
    for program in [src, " ".repeat(32769)] {
        p.put("module.aion", &program);
        let out = p.run(&args, 1);
        assert!(out.stdout.is_empty());
        assert!(
            String::from_utf8(out.stderr)
                .unwrap()
                .contains("E-RESOURCE-001")
        );
    }
}
