"""Build reviewed AION server projects on isolated, unprivileged Linux."""
from contextlib import contextmanager
from hashlib import sha256
from http.client import HTTPConnection, HTTPResponse
import json
import os
from pathlib import Path
import select
import signal
import socket
import subprocess
import tempfile
import time


def check(ok, data):
    if not ok:
        raise AssertionError(data)


def cli(*args):
    tool = Path("target/debug/aion").resolve()
    result = subprocess.run([tool, *args], capture_output=True, timeout=200)
    check(result.returncode == 0, result)
    return result.stdout


def event(proc, kind):
    check(select.select([proc.stdout], [], [], 5)[0], f"Timeout waiting for {kind}")
    line = proc.stdout.readline()
    check(line, (kind, proc.poll()))
    info = json.loads(line)
    check(info["event"] == kind, info)
    return info


@contextmanager
def running(binary):
    proc = subprocess.Popen([binary], stdout=subprocess.PIPE, stderr=subprocess.PIPE, bufsize=0)
    try:
        address = event(proc, "listening")["address"]
        host, port = address.split(":")
        check(host == "127.0.0.1" and int(port) > 0, address)
        yield proc, (host, int(port))
        event(proc, "stopped")
        check(proc.wait(timeout=4) == 0, proc.returncode)
        with socket.socket() as sock:
            sock.settimeout(1)
            check(sock.connect_ex((host, int(port))) != 0, "Listener still reachable")
    finally:
        if proc.poll() is None:
            proc.kill()
        proc.wait(timeout=5)
        proc.stdout.close()
        proc.stderr.close()


def request(address, path, expected, method="GET"):
    conn = HTTPConnection(*address, timeout=3)
    try:
        conn.request(method, path)
        response = conn.getresponse()
        data = json.loads(response.read())
        check(response.status == expected and response.getheader("Content-Type") == "application/json",
              (method, path, response.status, data))
        if expected == 200:
            check(data == {"status": "ok"}, data)
        if expected == 405:
            check(response.getheader("Allow") == "GET", response.getheaders())
    finally:
        conn.close()


def build(project):
    cli("lock", project)
    cli("check", project, "--locked")
    report = json.loads(cli("build", project, "--profile", "dev", "--target", "linux-x86_64", "--json"))
    binary = project / report["artifact"]
    subprocess.run(["pwsh", "-NoProfile", "-File", "tests/conformance/release.ps1",
                    binary.with_name("report.json"), "server-build"], check=True, timeout=30)
    check(json.loads(binary.with_name("report.json").read_text()) == report, report)
    check(sha256(binary.read_bytes()).hexdigest() == report["artifact_sha256"], report)
    check(sha256((project / "aion.lock").read_text().encode()).hexdigest() == report["lock_sha256"], report)
    check(report["verified"] is False and report["product"] == "server", report)
    return binary


def exercise(binary, finish):
    with running(binary) as (proc, address):
        for path in ["/healthz", "/readyz", "/startupz"]:
            request(address, path, 200)
        request(address, "/unknown", 404)
        request(address, "/cart/quote", 404)
        request(address, "/healthz", 405, "POST")
        with socket.create_connection(address, timeout=3) as client:
            client.sendall(b"GET /healthz HTTP/1.1\r\nHost: localhost\r\n")
            # The following connection must be accepted after the partial one.
            request(address, "/readyz", 200)
            start = time.monotonic()
            proc.send_signal(signal.SIGTERM)
            check(event(proc, "draining")["active"] >= 1, "Missing in-flight request")
            if finish:
                client.sendall(b"\r\n")
                response = HTTPResponse(client)
                response.begin()
                check(response.status == 200 and json.loads(response.read()) == {"status": "ok"}, "drain")
            check(proc.wait(timeout=3) == 0, "Shutdown failed")
            elapsed = time.monotonic() - start
            err = proc.stderr.read()
            if finish:
                check(not err, err)
            else:
                check(json.loads(err)["event"] == "drain_timeout" and 0.45 <= elapsed < 3, (err, elapsed))


def quote(address, body, status, expected, method="POST", media="application/json"):
    conn = HTTPConnection(*address, timeout=3)
    try:
        conn.request(method, "/cart/quote", body, {"Content-Type": media},
                     encode_chunked=isinstance(body, list))
        response = conn.getresponse()
        data = json.loads(response.read())
        check(response.status == status and data == expected, (body, response.status, data))
        check(response.getheader("Content-Type") == "application/json", response.getheaders())
        if status == 405:
            check(response.getheader("Allow") == "POST", response.getheaders())
    finally:
        conn.close()


def exercise_cart(tmp):
    project = Path(tmp) / "shop"
    subprocess.run([Path("target/debug/aion").resolve(), "new", "shop", "--template", "cart-server"],
                   cwd=tmp, check=True, timeout=10)
    manifest = project / "aion.toml"
    manifest.write_text(manifest.read_text().replace("127.0.0.1:8080", "127.0.0.1:0"))
    binary = build(project)
    example = Path("examples/shared-cart")

    def pricing(root):
        packages = json.loads((root / "aion.lock").read_text())["packages"]
        return next(pkg for pkg in packages if pkg["name"] == "pricing")

    check(pricing(project) == pricing(example), "Shared pricing lock mismatch")
    vectors = json.loads((example / "server/vectors.json").read_text())
    check(vectors["version"] == 1 and vectors["cases"], vectors)
    with running(binary) as (proc, address):
        for case in vectors["cases"]:
            quote(address, json.dumps(case["request"], ensure_ascii=False).encode(),
                  case["status"], case["response"])
        quote(address, b"", 405, {"error": "method_not_allowed"}, method="GET")
        quote(address, b"{}", 415, {"error": "expected_json"}, media="text/plain")
        for body in [b"x"*16385, [b"x"*16384, b"x"]]:
            quote(address, body, 413, {"error": "body_too_large"})
        request(address, "/readyz", 200)
        proc.send_signal(signal.SIGTERM)
        event(proc, "draining")
    source = project / "src/main.aion"
    source.write_text(source.read_text().replace("return 125;", "return 150;"))
    with running(build(project)) as (proc, address):
        quote(address, b'{"items":[{"product_id":1,"quantity":3}]}', 200, {"total_cents":450})
        proc.send_signal(signal.SIGTERM)
        event(proc, "draining")
    print("Shared pricing, HTTP cart vectors and server price change passed", flush=True)


def main():
    if os.geteuid() == 0:
        raise SystemExit("Run on an isolated non-root host")
    with tempfile.TemporaryDirectory() as tmp:
        exercise_cart(tmp)
        project = Path(tmp) / "hello-api"
        subprocess.run([Path("target/debug/aion").resolve(), "new", project.name, "--template", "server"],
                       cwd=tmp, check=True, timeout=10)
        manifest = project / "aion.toml"
        text = manifest.read_text().replace("127.0.0.1:8080", "127.0.0.1:0")
        manifest.write_text(text.replace("grace_ms = 2000", "grace_ms = 500"))
        binary = build(project)
        exercise(binary, True)
        exercise(binary, False)
        print("HTTP and graceful/forced SIGTERM drain passed", flush=True)
        source = project / "src/main.aion"
        source.write_text(source.read_text().replace("return true", "return false"))
        with socket.socket() as occupied:
            occupied.bind(("127.0.0.1", 0))
            occupied.listen()
            port = occupied.getsockname()[1]
            manifest.write_text(text.replace("/healthz", "/live").replace("127.0.0.1:0", f"127.0.0.1:{port}"))
            alternate = build(project)
            conflict = subprocess.run([alternate], capture_output=True, timeout=5)
            check(conflict.returncode == 1 and not conflict.stdout and
                  json.loads(conflict.stderr)["kind"] == "AddrInUse", conflict)
            print("Occupied port blocked and build reports passed", flush=True)
        with running(alternate) as (proc, address):
            request(address, "/healthz", 404)
            request(address, "/live", 503)
            request(address, "/readyz", 503)
            request(address, "/startupz", 200)
            proc.send_signal(signal.SIGINT)
            event(proc, "draining")
        print("AION health change, custom path and SIGINT passed", flush=True)


if __name__ == "__main__":
    main()
