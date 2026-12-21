"""Verify AION over stdio with the official MCP Python SDK."""

import argparse
import asyncio
from importlib.metadata import version
import json
from pathlib import Path
import subprocess
import tempfile

from mcp import Client, MCPError, StdioServerParameters
from mcp.types import TextContent


ROOT = Path(__file__).resolve().parents[1]
SDK_VERSION = "2.4.0"
BASE_TOOLS = ["language.spec", "target.list", "target.inspect"]
SCOPED_TOOLS = ["project.inspect", "workflow.report"]
TARGETS = ["linux-x86_64", "linux-arm64", "wasm32-wasip1"]
PROJECT = {
    "schema_version": "1.0", "name": "cart", "version": "0.1.0", "edition": "v0",
    "kind": "cli", "profile": "std", "entry": "src/main.aion",
    "targets": ["linux-x86_64"], "dependencies": ["pricing"],
}


def prepare_workflow(cli, root):
    def run(*args):
        return subprocess.run([cli, "workflow", *args], cwd=root.parent,
                              capture_output=True, check=True, timeout=10).stdout

    run("init", root, "--ui")
    run("transition", root, "analyst", "running", "--revision", "0")
    run("transition", root, "analyst", "passed", "--revision", "1",
        "--evidence", "1=review", "--evidence", "2=sign-off", "--artifact", "2=criteria.v1")
    run("cancel", root, "--revision", "2")
    report = json.loads(run("report", root))
    assert report["workflow_state"] == "canceled"
    return report


def open_client(cli, cwd, mode, *options):
    server = StdioServerParameters(
        command=str(cli), args=["mcp", "serve", "--transport", "stdio", *map(str, options)],
        cwd=cwd, encoding_error_handler="strict",
    )
    return Client(server, mode=mode, read_timeout_seconds=10)


async def check_catalog(client, protocol, expected):
    assert client.protocol_version == protocol, client.protocol_version
    assert client.server_info is not None and client.server_info.name == "aion"
    assert client.server_capabilities.tools is not None
    listing = await client.list_tools()
    assert [tool.name for tool in listing.tools] == expected
    assert listing.next_cursor is None


async def check_structured_result(client, tool, expected):
    result = await client.call_tool(tool, {})
    assert not result.is_error, result.content
    assert result.structured_content == expected, tool
    block, = result.content
    assert isinstance(block, TextContent)
    assert json.loads(block.text) == expected, tool


async def check_mode(cli, base, mode, protocol, workspace, workflow, report):
    async with open_client(cli, base, mode) as client:
        await check_catalog(client, protocol, BASE_TOOLS)
        await check_structured_result(client, "target.list", {"targets": TARGETS})
        for name in SCOPED_TOOLS:
            try:
                await client.call_tool(name, {})
            except MCPError as error:
                assert error.code == -32602
            else:
                raise AssertionError(f"Tool {name} was accepted without its startup flag")

    async with open_client(cli, base, mode, "--workspace", workspace, "--workflow", workflow) as client:
        await check_catalog(client, protocol, BASE_TOOLS + SCOPED_TOOLS)
        invalid = await client.call_tool("workflow.report", {"revision": 1})
        assert invalid.is_error and invalid.structured_content is None
        await check_structured_result(client, "project.inspect", PROJECT)
        await check_structured_result(client, "workflow.report", report)
    print(f"MCP {SDK_VERSION} over stdio ({mode}): {protocol} passed")


async def verify(cli):
    with tempfile.TemporaryDirectory() as directory:
        base = Path(directory).resolve()
        workspace = base / "test workspace"
        workspace.mkdir()
        (workspace / "aion.toml").write_bytes((ROOT / "tests/projects/cart/aion.toml").read_bytes())
        workflow = base / "test workflow"
        report = prepare_workflow(cli, workflow)
        for mode, protocol in [("auto", "2026-07-28"), ("legacy", "2025-11-25")]:
            await check_mode(cli, base, mode, protocol, workspace, workflow, report)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("aion", type=Path, help="path to the built AION CLI")
    args = parser.parse_args()
    installed_version = version("mcp")
    if installed_version != SDK_VERSION:
        parser.error(f"expected mcp=={SDK_VERSION}, found {installed_version}")
    asyncio.run(verify(args.aion.resolve(strict=True)))
