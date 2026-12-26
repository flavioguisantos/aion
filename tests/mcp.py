"""Exercise both stdio protocol revisions against the built CLI, offline."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from threading import Timer

CURRENT = "2026-07-28"
LEGACY = "2025-11-25"
VERSION = "io.modelcontextprotocol/protocolVersion"
CAPS = "io.modelcontextprotocol/clientCapabilities"
INFO = {"name": "aion", "version": "0.2.0"}
META = {"_meta": {VERSION: CURRENT, CAPS: {}}}
INIT = {"protocolVersion": LEGACY, "capabilities": {}, "clientInfo": {"name": "probe", "version": "1"}}
TARGETS = ["linux-x86_64", "linux-arm64", "wasm32-wasip1"]
ROOT = Path(__file__).resolve().parents[1]


def rpc(method, request_id, **params):
    return {"jsonrpc": "2.0", "id": request_id, "method": method, "params": params}


def notify(method, **params):
    return {"jsonrpc": "2.0", "method": method, "params": params}


def frame(message):
    if isinstance(message, bytes):
        return message
    return json.dumps(message, ensure_ascii=False).encode() + b"\r\n"


def command_for(binary):
    return [Path(binary).resolve(), "mcp", "serve", "--transport", "stdio"]


def exchange(messages, ids, *options, binary=None):
    command = [*(CLI if binary is None else command_for(binary)), *options]
    with tempfile.TemporaryDirectory() as cwd:
        result = subprocess.run(command, cwd=cwd, input=b"".join(map(frame, messages)),
                                capture_output=True, timeout=15, check=True)
        assert not list(Path(cwd).iterdir())
    assert b"PRIVATE" not in result.stdout + result.stderr
    assert result.stdout.endswith(b"\n")
    replies = [json.loads(line.decode()) for line in result.stdout.split(b"\n")[:-1]]
    assert [r.get("id") for r in replies] == ids
    for r in replies:
        assert r["jsonrpc"] == "2.0" and ("result" in r) != ("error" in r)
    return replies


def check_legacy():
    ready = notify("notifications/initialized")
    replies = exchange([
        ready, rpc("tools/list", 0), rpc("ping", 1), rpc("initialize", 2),
        rpc("initialize", 3, **INIT), rpc("tools/list", 4),
        notify("unknown"), notify("tools/call", name="target.list"),
        ready, rpc("tools/list", "á"), rpc("tools/call", 6, name="target.list"),
        notify("notifications/cancelled", requestId=6),
        rpc("initialize", 7, **INIT), rpc("unknown", 8), rpc("server/discover", 9),
    ], [0, 1, 2, 3, 4, "á", 6, 7, 8, 9])
    assert replies[0]["error"]["code"] == replies[2]["error"]["code"] == -32602
    assert replies[1]["result"] == {}
    assert replies[3]["result"] == {"protocolVersion": LEGACY, "serverInfo": INFO, "capabilities": {"tools": {}}}
    assert replies[4]["error"]["code"] == -32602
    assert replies[5]["result"].keys() == {"tools"}
    assert replies[6]["result"]["structuredContent"] == {"targets": TARGETS}
    assert [r["error"]["code"] for r in replies[-3:]] == [-32600, -32601, -32602]
    fallback, = exchange([rpc("initialize", 1, **(INIT | {"protocolVersion": "2025-03-26"}))], [1])
    assert fallback["result"]["protocolVersion"] == LEGACY
    return replies[5]["result"]["tools"]


def check_current(tools):
    # Discovery is optional. In particular it cannot enable later calls without metadata.
    replies = exchange([
        rpc("tools/list", -1, **META),
        rpc("server/discover", 2, **META),
        rpc("tools/call", 3, **META, name="language.spec", arguments={}),
        rpc("tools/call", 4, **META, name="target.list"),
        *(rpc("tools/call", t, **META, name="target.inspect", arguments={"target": t}) for t in TARGETS),
        rpc("tools/list", 5),
        rpc("server/discover", 6, _meta={VERSION: "draft", CAPS: {}}),
        rpc("tools/list", 7, _meta={VERSION: CURRENT}),
        rpc("tools/list", 8, _meta={CAPS: {}}),
        rpc("tools/list", 9, _meta={VERSION: CURRENT, CAPS: {}, "io.modelcontextprotocol/clientInfo": 1}),
    ], [-1, 2, 3, 4, *TARGETS, 5, 6, 7, 8, 9])
    results = [r["result"] for r in replies[:7]]
    assert all(r["resultType"] == "complete" for r in results)
    for result in results[:2]:
        assert result["ttlMs"] == 0 and result["cacheScope"] == "private"
    assert all("ttlMs" not in r and "cacheScope" not in r for r in results[2:])
    assert results[0]["tools"] == tools
    assert [t["name"] for t in tools] == ["language.spec", "target.list", "target.inspect"]
    for tool in tools:
        assert tool["annotations"] == {"readOnlyHint": True, "openWorldHint": False}
        assert tool["inputSchema"]["additionalProperties"] is False
        assert tool["inputSchema"]["type"] == "object"
    assert tools[2]["inputSchema"]["properties"]["target"]["enum"] == TARGETS
    assert tools[2]["outputSchema"] == json.loads((ROOT / "schemas/target.schema.json").read_bytes())
    assert results[1]["supportedVersions"] == [CURRENT, LEGACY]
    assert all(r["_meta"]["io.modelcontextprotocol/serverInfo"] == INFO for r in results)
    assert results[1]["capabilities"] == {"tools": {}}
    spec = (ROOT / "docs/language/spec.md").read_text(encoding="utf8")
    assert results[2]["content"] == [{"type": "text", "text": spec}]
    for result in results[3:]:
        assert result["isError"] is False and json.loads(result["content"][0]["text"]) == result["structuredContent"]
    assert results[3]["structuredContent"] == {"targets": TARGETS}
    for target, result in zip(TARGETS, results[4:], strict=True):
        descriptor = result["structuredContent"]
        assert descriptor["target_id"] == target and descriptor["status"] == "experimental"
        print(json.dumps(descriptor))  # Also validate with the repository's target schema.
    assert [r["error"]["code"] for r in replies[7:]] == [-32602, -32022, -32602, -32602, -32602]
    assert replies[8]["error"]["data"] == {"supported": [CURRENT, LEGACY], "requested": "draft"}


def check_errors():
    calls = [
        {"name": "project.inspect"}, {"name": "PRIVATE"}, {"name": "target.list", "arguments": []}, {},
        {"name": "target.inspect"}, {"name": "target.inspect", "arguments": {"target": 1}},
        {"name": "target.inspect", "arguments": {"target": "PRIVATE"}},
        {"name": "target.inspect", "arguments": {"target": TARGETS[0], "path": "../PRIVATE"}},
        {"name": "language.spec", "arguments": {"path": "../PRIVATE"}},
        {"name": "target.list", "arguments": {"command": "PRIVATE"}},
    ]
    replies = exchange([rpc("tools/call", i, **META, **call) for i, call in enumerate(calls)], list(range(len(calls))))
    assert all(r["error"]["code"] == -32602 for r in replies[:4])
    assert all(r["result"]["isError"] and "structuredContent" not in r["result"] for r in replies[4:])
    replies = exchange([
        b"\xff\n", b"{\n", [], rpc("ping", None), rpc("ping", 1.5), rpc("ping", True),
        b" " * 65537 + frame(rpc("ping", 333)), b"[" * 200 + b"]" * 200 + b"\n",
        rpc("ping", 9223372036854775807), b'{"jsonrpc":"2.0","method":"ping","id":5}',
    ], [None] * 8 + [9223372036854775807, None])
    assert [r["error"]["code"] for r in replies[:8]] == [-32700, -32700] + [-32600] * 5 + [-32700]
    assert replies[8]["result"] == {} and replies[9]["error"]["code"] == -32700
    exact = frame(rpc("ping", 11)).rjust(65537)
    boundary = exchange([exact, b" " + exact, rpc("ping", 12)], [11, None, 12])
    assert boundary[1]["error"]["code"] == -32600
    assert subprocess.run([*CLI[:-1], "http"], capture_output=True, timeout=5).returncode == 2


def check_project(tools):
    inspect = {"name": "project.inspect"}
    call = rpc("tools/call", 1, **META, **inspect)
    cart = {"schema_version": "1.0", "name": "cart", "version": "0.1.0", "edition": "v0",
            "kind": "cli", "profile": "std", "entry": "src/main.aion",
            "targets": ["linux-x86_64"], "dependencies": ["pricing"]}
    for project, expected in [
        ("examples/shared-cart/server", cart | {"kind": "server", "name": "hello"}),
        ("examples/shared-cart/packages/pricing", cart | {
            "kind": "lib", "entry": "src/lib.aion", "name": "pricing",
            "targets": sorted(TARGETS), "profile": "core", "dependencies": []}),
    ]:
        reply, = exchange([call], [1], "--workspace", ROOT / project)
        assert reply["result"]["structuredContent"] == expected

    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp).resolve() / "PRIVATE project á"
        root.mkdir()
        manifest = root / "aion.toml"
        raw = (ROOT / "tests/projects/cart/aion.toml").read_bytes()
        exact = (raw + b"\n# PRIVATE").ljust(65536)
        manifest.write_bytes(exact)
        # No sources, lock or packages. The inspector must require none of them.
        replies = exchange([
            rpc("tools/list", 0, **META), call, rpc("initialize", 2, **INIT),
            notify("notifications/initialized"), rpc("tools/list", 3),
            rpc("tools/call", 4, **inspect, arguments={}),
            rpc("tools/call", 5, **inspect, arguments={"path": "../PRIVATE"}),
            rpc("tools/call", 6, **META, **inspect, arguments={"workspace": str(root)}),
            rpc("tools/call", 7, **META, **inspect, arguments=None),
            rpc("tools/call", 8, **META, name="target.list"),
        ], list(range(9)), "--workspace", root)
        catalog = replies[0]["result"]["tools"]
        assert catalog == replies[3]["result"]["tools"] and catalog[:-1] == tools
        tool = catalog[-1]
        assert tool["name"] == "project.inspect" and tool["annotations"] == tools[0]["annotations"]
        assert tool["inputSchema"] == tools[0]["inputSchema"]
        schema = tool["outputSchema"]
        assert schema["additionalProperties"] is False
        assert set(schema["required"]) == set(schema["properties"]) == set(cart)
        for i in (1, 4):
            result = replies[i]["result"]
            assert result["isError"] is False and result["structuredContent"] == cart
            assert json.loads(result["content"][0]["text"]) == cart
        for i in (5, 6):
            assert replies[i]["result"]["isError"] and "structuredContent" not in replies[i]["result"]
        assert replies[7]["error"]["code"] == -32602
        assert replies[8]["result"]["structuredContent"] == {"targets": TARGETS}
        assert list(root.iterdir()) == [manifest] and manifest.read_bytes() == exact

        check_deletion("--workspace", manifest, call, cart)
        invalid = [b"PRIVATE =", raw.replace(b"packages/pricing", b"../PRIVATE"),
                   raw.replace(b"src/main.aion", b"../PRIVATE"), raw + b'\nsecret = "PRIVATE"']
        check_scope_errors("--workspace", "aion.toml", raw, invalid)


def check_deletion(flag, path, call, expected):
    # The startup snapshot survives subsequent deletion, even before the first inspection.
    with subprocess.Popen([*CLI, flag, path.parent], cwd=path.parent.parent, stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE) as child:
        timer = Timer(15, child.kill)
        timer.start()
        try:
            child.stdin.write(frame(rpc("ping", 0)))
            child.stdin.flush()
            assert json.loads(child.stdout.readline())["result"] == {}
            path.unlink()
            out, err = child.communicate(frame(call), timeout=10)
            assert child.returncode == 0 and not err
            assert json.loads(out)["result"]["structuredContent"] == expected
        finally:
            timer.cancel()
            if child.poll() is None:
                child.kill()


def reject_startup(*args, status=3):
    result = subprocess.run([*CLI, *args], capture_output=True, input=frame(rpc("ping", 1)), timeout=5)
    assert result.returncode == status and result.stdout == b""
    assert result.stderr and b"PRIVATE" not in result.stderr


def check_scope_errors(flag, filename, raw, invalid):
    def reject(*args, status=3):
        reject_startup(flag, *args, status=status)

    with tempfile.TemporaryDirectory() as temp:
        base = Path(temp).resolve()
        root = base / "PRIVATE"
        root.mkdir()
        path = root / filename
        reject(status=2)
        reject(root, flag, root, status=2)
        reject(root)
        path.mkdir()
        reject(root)
        path.rmdir()
        for data in [b"", b"\xff", raw.ljust(65537), *invalid]:
            path.write_bytes(data)
            reject(root)
        path.write_bytes(raw)
        reject(path)
        reject(root / ".." / "PRIVATE")
        reject("PRIVATE")
        linked = base / "other"
        os.link(path, linked)
        reject(root)
        path.unlink()
        if os.name == "nt":
            import _winapi
            _winapi.CreateJunction(str(root), str(base / "junction"))
            path.write_bytes(raw)
            reject(base / "junction")
            reject(str(root) + ":PRIVATE")
            reject("\\\\?\\" + str(root))
        else:
            path.symlink_to(linked)
            reject(root)
            path.unlink()
            os.mkfifo(path)
            reject(root)
            path.unlink()
            path.write_bytes(raw)
            (base / "link").symlink_to(root, target_is_directory=True)
            reject(base / "link")
            (base / "ancestor").symlink_to(base, target_is_directory=True)
            reject(base / "ancestor/PRIVATE")


def check_workflow(tools):
    call = rpc("tools/call", 1, **META, name="workflow.report")
    cart = ROOT / "tests/projects/cart"
    for options in [(), ("--workspace", cart)]:
        reply, = exchange([call], [1], *options)
        assert reply["error"]["code"] == -32602

    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp).resolve() / "PRIVATE workflow á"

        def workflow(command, *args):
            result = subprocess.run([CLI[0], "workflow", command, root, *args], check=True,
                                    capture_output=True, timeout=5)
            return json.loads(result.stdout)

        workflow("init", "--ui")
        workflow("transition", "analyst", "running", "--revision", "0")
        workflow("transition", "analyst", "passed", "--revision", "1",
                 "--evidence", "1=review", "--evidence", "2=sign-off", "--artifact", "2=criteria.v1")
        workflow("cancel", "--revision", "2")
        expected = workflow("report")
        assert expected["workflow_state"] == "canceled"
        path = root / "workflow.json"
        raw = path.read_bytes()
        (root / "workflow.lock").unlink()
        stage = root / "workflow.tmp"
        stage.write_bytes(b"PRIVATE")
        replies = exchange([
            rpc("tools/list", 0, **META), call, rpc("initialize", 2, **INIT),
            notify("notifications/initialized"), rpc("tools/list", 3),
            rpc("tools/call", 4, name="workflow.report", arguments={}),
            rpc("tools/call", 5, name="workflow.report", arguments={"path": "../PRIVATE"}),
            rpc("tools/call", 6, **META, name="workflow.report", arguments={"revision": 1}),
            rpc("tools/call", 7, **META, name="workflow.report", arguments=None),
            rpc("tools/call", 8, **META, name="project.inspect"),
        ], list(range(9)), "--workflow", root)
        catalog = replies[0]["result"]["tools"]
        assert catalog == replies[3]["result"]["tools"] and catalog[:-1] == tools
        tool = catalog[-1]
        assert tool["name"] == "workflow.report" and tool["annotations"] == tools[0]["annotations"]
        assert tool["inputSchema"] == tools[0]["inputSchema"]
        assert tool["outputSchema"] == json.loads((ROOT / "schemas/workflow-report.schema.json").read_bytes())
        for i in (1, 4):
            result = replies[i]["result"]
            assert result["isError"] is False and result["structuredContent"] == expected
            assert json.loads(result["content"][0]["text"]) == expected
        for i in (5, 6):
            assert replies[i]["result"]["isError"] and "structuredContent" not in replies[i]["result"]
        assert replies[7]["error"]["code"] == replies[8]["error"]["code"] == -32602
        print(json.dumps(replies[1]["result"]["structuredContent"]))  # Validate the advertised schema in CI.

        for options in [("--workspace", cart, "--workflow", root), ("--workflow", root, "--workspace", cart)]:
            listing, report, project = exchange([
                rpc("tools/list", 0, **META), call, rpc("tools/call", 2, **META, name="project.inspect"),
            ], [0, 1, 2], *options)
            both = listing["result"]["tools"]
            assert both[:-2] == tools and both[-2]["name"] == "project.inspect" and both[-1] == tool
            assert report["result"]["structuredContent"] == expected
            assert project["result"]["structuredContent"]["name"] == "cart"
        reject_startup("--workspace", cart, "--workflow", cart)
        reject_startup("--workflow", root, "--workspace", root)
        assert set(root.iterdir()) == {path, stage} and path.read_bytes() == raw and stage.read_bytes() == b"PRIVATE"
        check_deletion("--workflow", path, call, expected)
        invalid = [b'{"PRIVATE":1}', raw.rstrip(b"\n") + b"\r\n", raw.replace(b'"gate":2', b'"gate":1'),
                   raw.replace(b'"workflow_state":"canceled"', b'"workflow_state":"active"')]
        check_scope_errors("--workflow", "workflow.json", raw, invalid)


if __name__ == "__main__":
    CLI = command_for(sys.argv[1])
    tools = check_legacy()
    check_current(tools)
    check_errors()
    if sys.platform in ("linux", "win32"):
        check_project(tools)
        check_workflow(tools)
