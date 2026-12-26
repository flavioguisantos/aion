"""Exercise manual workflow tracking against the reviewed local hello-api server."""

import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from mcp import META, exchange, rpc


TARGETS = {"x86_64": "linux-x86_64", "aarch64": "linux-arm64"}
SPECIALISTS = {
    "--ui": "ux_designer",
    "--database": "database_specialist",
    "--infrastructure": "devops",
    "--public-docs": "technical_writer",
}
DEPENDENCIES = {
    "analyst": [],
    "architect": ["analyst"],
    "ux_designer": ["architect"],
    "database_specialist": ["architect"],
    "developer": ["architect", "ux_designer", "database_specialist"],
    "devops": ["developer"],
    "technical_writer": ["developer"],
    "qa": ["developer", "ux_designer", "database_specialist"],
    "security_release": ["qa", "devops", "technical_writer"],
}
CHECKS = ["health", "readiness", "startup", "cart_route", "sigterm"]


def verify_plan(plan, flags):
    assert plan["scope"] == "workflow.plan" and plan["planning_only"] is True
    assert plan["permissions"] == []
    assert plan["signals"] == {flag[2:].replace("-", "_"): flag in flags for flag in SPECIALISTS}
    selected = set(DEPENDENCIES) - {role for flag, role in SPECIALISTS.items() if flag not in flags}
    assert [item["role"] for item in plan["roles"]] == list(DEPENDENCIES)
    for role in plan["roles"]:
        name = role["role"]
        is_selected = name in selected
        assert role["reason"] and role["selected"] == is_selected, role
        dependencies = [dep for dep in DEPENDENCIES[name] if dep in selected] if is_selected else []
        assert role["depends_on"] == dependencies, role
        assert bool(role["gates"]) == bool(role["deliverables"]) == is_selected, role


def demonstrate(binary, target, root, evidence):
    def cli(*args, status=0, stderr=b"", timeout=10):
        result = subprocess.run([binary, *args], cwd=root, capture_output=True, timeout=timeout)
        assert result.returncode == status and result.stderr == stderr, result
        return result.stdout

    def record(name, data):
        (evidence / name).write_bytes(data)
        return json.loads(data)

    def diagnostic(data, code):
        assert [item["code"] for item in data["diagnostics"]] == [code], data
        return data["diagnostics"][0]

    workflow = root / "manual"
    state_file = workflow / "workflow.json"
    project = root / "hello-api"
    cli("new", project.name, "--template", "server", "--target", target, stderr=b"OK\n")
    manifest = project / "aion.toml"
    config = manifest.read_bytes()
    assert config.count(b"127.0.0.1:8080") == 1
    manifest.write_bytes(config.replace(b"127.0.0.1:8080", b"127.0.0.1:0"))
    source = project / "src/main.aion"
    healthy = source.read_bytes()
    assert healthy.count(b"return true;") == 1

    base = record("plan-base.json", cli("workflow", "plan"))
    expanded = record("plan-all-specialists.json", cli("workflow", "plan", *SPECIALISTS))
    verify_plan(base, ())
    verify_plan(expanded, SPECIALISTS)
    state = json.loads(cli("workflow", "init", workflow))
    assert state["signals"] == base["signals"] and state["history"] == []
    selected = [role["role"] for role in base["roles"] if role["selected"]]
    for planned, initialized in zip(base["roles"], state["roles"], strict=True):
        assert initialized["state"] == ("pending" if planned["selected"] else "skipped"), initialized
        assert all(initialized[key] == value for key, value in planned.items()), initialized

    def change(command, *args, references=(), status=0):
        nonlocal state
        raw = cli("workflow", command, workflow, *args, "--revision", str(state["revision"]),
                  *references, status=status)
        if status == 0:
            updated = json.loads(raw)
            assert updated["revision"] == state["revision"] + 1
            assert updated["manual_only"] is True and updated["permissions"] == []
            state = updated
        return raw

    passes = {}

    def complete(role, gates, artifacts):
        args = []
        for flag, refs in [("--evidence", dict(enumerate(gates, 1))), ("--artifact", artifacts)]:
            for index, ref in refs.items():
                assert (evidence / ref).is_file(), ref
                args.extend((flag, f"{index}={ref}"))
        change("transition", role, "passed", references=args)
        passes[role] = (state["revision"], gates, artifacts)

    scope = "fixture-acceptance.txt"
    (evidence / scope).write_text(
        "Operator fixture attestation.\n"
        "Scope is an internal hello-api health handler change. No UI, database, infrastructure or public docs.\n"
        "The unhealthy handler must fail the HTTP health probe and prevent QA from starting.\n"
        "Restoring the handler must pass the locked check, five server checks and offline audit.\n"
        "The CLI and MCP must agree on the report, including evidence and two developer attempts.\n",
        encoding="utf-8",
    )
    design = "fixture-design.txt"
    (evidence / design).write_text(
        "Operator fixture attestation.\n"
        "Use the checked-in server template and locked bundled Rust HTTP adapter.\n"
        "Compile offline in isolation as an unprivileged user. Use an ephemeral IPv4 loopback port.\n"
        "Change only the AION health result between attempts. Recompute the project lock on each change.\n",
        encoding="utf-8",
    )
    change("transition", "analyst", "running")
    complete("analyst", [scope, scope], {2: scope})
    change("transition", "architect", "running")
    complete("architect", [design], {2: design})
    change("transition", "developer", "running")

    unhealthy = healthy.replace(b"return true;", b"return false;")
    source.write_bytes(unhealthy)
    (evidence / "unhealthy.aion").write_bytes(unhealthy)
    cli("lock", project, "--json")
    lock = project / "aion.lock"
    failed_lock = lock.read_bytes()
    test_args = ("test", project, "--target", target, "--json")
    failed = record("test-failure.json", cli(*test_args, status=1, timeout=205))
    assert diagnostic(failed, "E-SERVER-004")["message"] == "Server health probe failed", failed
    change("transition", "developer", "failed")
    snapshot = state_file.read_bytes()
    failed_report = record("report-after-failure.json", cli("workflow", "report", workflow))
    roles = {role["role"]: role for role in failed_report["roles"]}
    assert roles["developer"]["state"] == "failed" and roles["developer"]["attempts"] == 1
    assert roles["qa"]["state"] == "pending" and roles["qa"]["attempts"] == 0
    blocked = record("qa-blocked.json", change("transition", "qa", "running", status=1))
    diagnostic(blocked, "E-WORKFLOW-TRANSITION")
    assert state_file.read_bytes() == snapshot

    source.write_bytes(healthy)
    (evidence / "main.aion").write_bytes(healthy)
    (evidence / "aion.toml").write_bytes(manifest.read_bytes())
    cli("lock", project, "--json")
    recovered_lock = lock.read_bytes()
    assert recovered_lock != failed_lock
    (evidence / "aion.lock").write_bytes(recovered_lock)
    lock_hash = sha256(recovered_lock).hexdigest()
    change("retry", "developer")
    assert state["history"][-1]["from"] == "failed" and state["history"][-1]["to"] == "running"

    check = json.loads(cli("check", project, "--locked", "--json"))
    assert check["scope"] == "semantic" and check["diagnostics"] == [], check
    test_report = json.loads(cli(*test_args, timeout=205))
    assert test_report["scope"] == "server" and test_report["target"] == target, test_report
    assert test_report["passed"] == CHECKS and test_report["tests"] == len(CHECKS), test_report
    assert test_report["lock_sha256"] == lock_hash and not (project / "out").exists(), test_report
    verification = "check-and-test.json"
    (evidence / verification).write_text(
        json.dumps({"check": check, "test": test_report}, indent=2) + "\n", encoding="utf-8",
    )
    complete("developer", [verification], {1: "main.aion"})

    change("transition", "qa", "running")
    complete("qa", [scope, verification], {2: verification})
    change("transition", "security_release", "running")
    audit = record("audit.json", cli("audit", project, "--dependencies", "--capabilities", "--json"))
    assert audit["scope"] == "server-audit" and audit["target"] == target, audit
    assert audit["lock_sha256"] == lock_hash and audit["runtime"]["crates"], audit
    assert audit["vulnerability_scan"] == "not_run" and audit["verified"] is False, audit
    assert audit["capabilities"]["network_listen"] == "127.0.0.1:0", audit
    assert audit["capabilities"]["worker_store"] is None and audit["capabilities"]["cart"] is False, audit
    assert not ({"pod_ipv4", "metrics_listen"} & audit["capabilities"].keys()), audit
    review = "fixture-review.txt"
    (evidence / review).write_text(
        "Operator fixture attestation. The offline audit checks the recovered lock and loopback capability.\n"
        "The fixture reuses the server test report as QA evidence. An independent reviewer is outside this run.\n"
        "The fixture grants no approval for external actions. Packaging, publication and deployment are outside this run.\n",
        encoding="utf-8",
    )
    complete("security_release", ["audit.json", review], {})

    snapshot = state_file.read_bytes()
    report = record("workflow-report.json", cli("workflow", "report", workflow))
    assert report["scope"] == "workflow.report" and report["workflow_state"] == "active"
    assert report["revision"] == state["revision"] and report["manual_only"] is True and report["permissions"] == []
    assert [role["role"] for role in report["roles"] if role["selected"]] == selected
    for role in report["roles"]:
        name = role["role"]
        if name in passes:
            revision, gates, artifacts = passes[name]
            assert role["state"] == "passed" and role["passed_revision"] == revision, role
            assert role["attempts"] == (2 if name == "developer" else 1), role
            assert [item["reference"] for item in role["gates"]] == gates, role
            assert [item["reference"] for item in role["deliverables"]] == [
                artifacts.get(index) for index in range(1, len(role["deliverables"]) + 1)
            ], role
        else:
            assert role["state"] == "skipped" and role["attempts"] == 0, role
            assert role["gates"] == role["deliverables"] == [], role

    listing, mcp_report, inspected = exchange([
        rpc("tools/list", 0, **META),
        rpc("tools/call", 1, **META, name="workflow.report", arguments={}),
        rpc("tools/call", 2, **META, name="project.inspect", arguments={}),
    ], [0, 1, 2], "--workspace", project, "--workflow", workflow, binary=binary)
    tools = listing["result"]["tools"]
    assert [tool["name"] for tool in tools] == [
        "language.spec", "target.list", "target.inspect", "project.inspect", "workflow.report"
    ], tools
    assert all(tool["annotations"]["readOnlyHint"] is True for tool in tools), tools
    result = mcp_report["result"]
    assert result["isError"] is False and result["structuredContent"] == report, result
    assert json.loads(result["content"][0]["text"]) == report, result
    inspected = inspected["result"]["structuredContent"]
    assert inspected["name"] == project.name and inspected["entry"] == "src/main.aion", inspected
    assert inspected["targets"] == [target], inspected
    assert state_file.read_bytes() == snapshot and lock.read_bytes() == recovered_lock
    (evidence / "workflow.json").write_bytes(snapshot)
    (evidence / "mcp-report.json").write_text(json.dumps(result["structuredContent"]) + "\n", encoding="utf-8")
    (evidence / "mcp-project.json").write_text(json.dumps(inspected) + "\n", encoding="utf-8")

    print(f"{target}: 5 manual roles passed, developer recovered on attempt 2, "
          "9 roles planned in expanded scope, and CLI/MCP reports matched.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path, help="built AION CLI")
    parser.add_argument("--evidence-dir", type=Path, help="new directory for verified evidence")
    opts = parser.parse_args()
    if sys.platform != "linux" or os.geteuid() == 0 or os.uname().machine not in TARGETS:
        parser.error("Use an isolated non-root native Linux GNU x86_64 or ARM64 host.")
    if opts.evidence_dir and (opts.evidence_dir.exists() or opts.evidence_dir.is_symlink()):
        parser.error("The evidence directory must be new.")
    with tempfile.TemporaryDirectory(prefix="aion-workflow-service-", dir="/tmp") as temp:
        root = Path(temp)
        evidence = root / "evidence"
        evidence.mkdir()
        demonstrate(opts.binary.resolve(strict=True), TARGETS[os.uname().machine], root, evidence)
        if opts.evidence_dir:
            shutil.copytree(evidence, opts.evidence_dir)


if __name__ == "__main__":
    main()
