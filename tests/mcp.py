"""Exercise both stdio protocol revisions against the built CLI, offline."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile

CLI = [sys.argv[1], "mcp", "serve", "--transport", "stdio"]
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


def exchange(messages, ids):
    with tempfile.TemporaryDirectory() as cwd:
        result = subprocess.run(CLI, cwd=cwd, input=b"".join(map(frame, messages)),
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


if __name__ == "__main__":
    check_current(check_legacy())
    check_errors()
