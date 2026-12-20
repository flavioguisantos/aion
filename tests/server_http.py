"""Build reviewed AION server projects on isolated, unprivileged Linux."""
from contextlib import contextmanager
from concurrent.futures import ThreadPoolExecutor
import argparse
import fcntl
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


TARGET, ARCH, MACHINE = {
    "x86_64": ("linux-x86_64", "amd64", 62),
    "aarch64": ("linux-arm64", "arm64", 183),
}[os.uname().machine]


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


def metrics_snapshot(body, content_type):
    check(content_type == "text/plain; version=0.0.4; charset=utf-8", content_type)
    check(body.endswith("\n"), body)
    lines = body.splitlines()
    check(len(lines) == 10 and lines[0].startswith("# HELP aion_http_responses_total ")
          and lines[1] == "# TYPE aion_http_responses_total counter"
          and lines[7].startswith("# HELP aion_http_active_connections ")
          and lines[8] == "# TYPE aion_http_active_connections gauge", body)
    samples = [line.rsplit(" ", 1) for line in (*lines[2:7], lines[9])]
    classes = [f"{i}xx" for i in range(1, 6)]
    expected = [f'aion_http_responses_total{{status_class="{name}"}}' for name in classes]
    expected.append("aion_http_active_connections")
    check([name for name, _ in samples] == expected, body)
    check(all(value.isascii() and value.isdecimal() for _, value in samples), body)
    values = [int(value) for _, value in samples]
    return {"responses": dict(zip(classes, values[:-1])), "active_connections": values[-1]}


def scrape(address, path="/metrics", method="GET", status=200):
    conn = HTTPConnection(*address, timeout=3)
    try:
        conn.request(method, path)
        response = conn.getresponse()
        body = response.read().decode()
        check(response.status == status, (path, method, response.status, body))
        check(response.getheader("Cache-Control") == "no-store", response.getheaders())
        if status == 200:
            return metrics_snapshot(body, response.getheader("Content-Type"))
        if status == 405:
            check(response.getheader("Allow") == "GET", response.getheaders())
    finally:
        conn.close()


def test_server(project, lock_hash):
    data = cli("test", project, "--target", TARGET, "--json")
    report = json.loads(data)
    check(report["target"] == TARGET, report)
    check(report["lock_sha256"] == lock_hash and not (project / "out").exists(), report)
    with tempfile.NamedTemporaryFile() as output:
        output.write(data)
        output.flush()
        subprocess.run(["pwsh", "-NoProfile", "-File", "tests/conformance/release.ps1",
                        output.name, "server-test"], check=True, timeout=30)
    print("CLI server tests passed", project.name, flush=True)


def build(project):
    cli("lock", project)
    cli("check", project, "--locked")
    audit = json.loads(cli("audit", project, "--json"))
    check(audit["packages"] == json.loads((project / "aion.lock").read_text())["packages"], audit)
    check(audit["capabilities"]["worker_store"] == ("receipts" if project.name == "shop" else None), audit)
    check(audit["verified"] is False and audit["vulnerability_scan"] == "not_run", audit)
    if not (project / "out").exists():
        test_server(project, audit["lock_sha256"])
    report = json.loads(cli("build", project, "--profile", "dev", "--target", TARGET, "--json"))
    check(report["target"] == audit["target"] == TARGET, report)
    binary = project / report["artifact"]
    check(int.from_bytes(binary.read_bytes()[18:20], "little") == MACHINE, binary)
    inventory = project / report["sbom"]
    properties = json.loads(inventory.read_bytes())["metadata"]["properties"]
    check({"name": "aion:target", "value": TARGET} in properties, properties)
    check(inventory == binary.with_name("sbom.cdx.json"), inventory)
    check(inventory.read_bytes() == cli("sbom", project, "--json"), "Build SBOM mismatch")
    check(sha256(inventory.read_bytes()).hexdigest() == report["sbom_sha256"], report)
    check(audit["lock_sha256"] == report["lock_sha256"], report)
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
        request(address, "/metrics", 404)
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


ORDER = b'{"items":[{"product_id":1,"quantity":3}]}'


def deliver(binary, cwd, key, body=ORDER, status=0):
    result = subprocess.run([binary, "--worker", key], cwd=cwd, input=body,
                            capture_output=True, timeout=5)
    check(result.returncode == status and not result.stderr, result)
    return json.loads(result.stdout)


def exercise_worker(binary, project):
    store = project / "receipts"
    store.mkdir(mode=0o700)
    for key, body, error in [
        ("../escape", ORDER, "invalid_id"),
        ("retry", b"x"*16385, "body_too_large"),
        ("retry", ORDER.replace(b'3', b'-1'), "E-DOMAIN-NEGATIVE_QUANTITY"),
        ("retry", ORDER[:-1] + b',"total_cents":1}', "total_mismatch"),
        ("retry", b'{"items":[]}', "invalid_cart"),
    ]:
        check(deliver(binary, project, key, body, 2) == {"error": error}, key)
    check(not list(store.iterdir()), "Failed inputs reserved IDs")
    # Stop a delivery while publication is blocked. Retry must remain possible.
    fd = os.open(store, os.O_RDONLY)
    try:
        fcntl.flock(fd, fcntl.LOCK_EX)
        with subprocess.Popen([binary, "--worker", "retry"], cwd=project,
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE) as proc:
            proc.stdin.write(ORDER)
            proc.stdin.close()
            time.sleep(0.15)
            proc.terminate()
            check(proc.wait(timeout=3) == -signal.SIGTERM and not proc.stdout.read(), "early ack")
    finally:
        os.close(fd)
    check(not list(store.iterdir()), "Interrupted delivery committed")
    with ThreadPoolExecutor(max_workers=8) as pool:
        answers = list(pool.map(lambda _: deliver(binary, project, "retry"), range(16)))
    check(sum(a["event"] == "committed" for a in answers) == 1, answers)
    check(sum(a["event"] == "replayed" for a in answers) == 15, answers)
    check(all(a["result"] == {"total_cents": 375} for a in answers), answers)
    receipt = store / "retry.json"
    saved = receipt.read_bytes()
    check(list(store.iterdir()) == [receipt] and json.loads(saved)["total_cents"] == 375, saved)
    check(deliver(binary, project, "retry", ORDER.replace(b'3', b'4'), 2)
          == {"error": "id_conflict"}, "conflicting key")
    check(receipt.read_bytes() == saved, "Receipt replaced")
    # Reader disappears before the process starts. A lost acknowledgement must be retryable.
    reader, writer = os.pipe()
    os.close(reader)
    try:
        lost = subprocess.run([binary, "--worker", "lost"], cwd=project, input=ORDER,
                              stdout=writer, stderr=subprocess.PIPE, timeout=5)
    finally:
        os.close(writer)
    check(lost.returncode != 0 and (store / "lost.json").is_file(), lost)
    check(deliver(binary, project, "lost")["event"] == "replayed", "lost acknowledgement")
    bad = store / "broken.json"
    bad.write_bytes(b"{")
    link = store / "alias.json"
    link.symlink_to(receipt)
    for key in ["broken", "alias"]:
        check(deliver(binary, project, key, status=1) == {"error": "storage_or_io"}, key)
    check(bad.read_bytes() == b"{" and link.is_symlink(), "Invalid receipt overwritten")
    store.chmod(0o755)
    check(deliver(binary, project, "open", status=1) == {"error": "storage_or_io"}, "public store")
    store.chmod(0o700)


def exercise_cart(tmp, evidence):
    project = Path(tmp) / "shop"
    subprocess.run([Path("target/debug/aion").resolve(), "new", "shop", "--template", "cart-server", "--target", TARGET],
                   cwd=tmp, check=True, timeout=10)
    manifest = project / "aion.toml"
    with socket.socket() as candidate:
        candidate.bind(("127.0.0.1", 0))
        metrics_address = candidate.getsockname()
    manifest.write_text(manifest.read_text().replace("127.0.0.1:8080", "127.0.0.1:0").replace("/startupz", "/metrics")
                        + f'metrics_listen = "127.0.0.1:{metrics_address[1]}"\n')
    binary = build(project)
    if evidence:
        evidence.mkdir()
        for file in [binary.with_name("sbom.cdx.json"), binary.with_name("report.json"), project / "aion.lock"]:
            (evidence / file.name).write_bytes(file.read_bytes())
    example = Path("examples/shared-cart")

    def pricing(root):
        packages = json.loads((root / "aion.lock").read_text())["packages"]
        return next(pkg for pkg in packages if pkg["name"] == "pricing")

    check(pricing(project) == pricing(example), "Shared pricing lock mismatch")
    exercise_worker(binary, project)
    vectors = json.loads((example / "server/vectors.json").read_text())
    check(vectors["version"] == 1 and vectors["cases"], vectors)
    with running(binary) as (proc, address):
        check(not any(scrape(metrics_address)["responses"].values()), "Fresh counters are nonzero")
        scrape(metrics_address, "/healthz", status=404)
        scrape(metrics_address, method="POST", status=405)
        request(address, "/metrics", 200)
        request(address, "/unknown", 404)
        quote(address, ORDER, 200, {"total_cents": 375})
        with socket.create_connection(address, timeout=3) as client:
            client.sendall(b"GET /healthz HTTP/1.1\r\nHost: localhost\r\n")
            request(address, "/readyz", 200)
            sample = scrape(metrics_address)
            check(sample["active_connections"] >= 1 and sample["responses"] ==
                  {"1xx": 0, "2xx": 1, "3xx": 0, "4xx": 1, "5xx": 0}, sample)
        for case in vectors["cases"]:
            quote(address, json.dumps(case["request"], ensure_ascii=False).encode(),
                  case["status"], case["response"])
        quote(address, b"", 405, {"error": "method_not_allowed"}, method="GET")
        quote(address, b"{}", 415, {"error": "expected_json"}, media="text/plain")
        for body in [b"x"*16385, [b"x"*16384, b"x"]]:
            quote(address, body, 413, {"error": "body_too_large"})
        request(address, "/readyz", 200)
        with socket.create_connection(metrics_address, timeout=3) as idle_scrape:
            idle_scrape.sendall(b"GET /metrics HTTP/1.1\r\nHost: localhost\r\n")
            proc.send_signal(signal.SIGTERM)
            event(proc, "draining")
            with socket.socket() as sock:
                sock.settimeout(1)
                check(sock.connect_ex(metrics_address) != 0, "Metrics listener still reachable during drain")
    with socket.socket() as occupied:
        occupied.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        occupied.bind(metrics_address)
        occupied.listen()
        conflict = subprocess.run([binary], capture_output=True, timeout=5)
        check(conflict.returncode == 1 and not conflict.stdout and
              json.loads(conflict.stderr)["kind"] == "AddrInUse", conflict)
    print("Loopback metrics, bounded counters, active connections and listener shutdown passed", flush=True)
    source = project / "src/main.aion"
    source.write_text(source.read_text().replace("return 125;", "return 150;"))
    changed = build(project)
    reordered = b'{"items": [ {"quantity":3, "product_id":1} ]}'
    check(deliver(changed, project, "retry", reordered) ==
          {"event": "replayed", "id": "retry", "result": {"total_cents": 375}}, "lost receipt")
    check(deliver(changed, project, "fresh") ==
          {"event": "committed", "id": "fresh", "result": {"total_cents": 450}}, "new job")
    print("Worker interruption, concurrent replay, conflicts and restart passed", flush=True)
    with running(changed) as (proc, address):
        quote(address, b'{"items":[{"product_id":1,"quantity":3}]}', 200, {"total_cents":450})
        proc.send_signal(signal.SIGTERM)
        event(proc, "draining")
    print("Shared pricing, HTTP cart vectors and server price change passed", flush=True)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--evidence", type=Path)
    args = parser.parse_args()
    if os.geteuid() == 0:
        raise SystemExit("Run on an isolated non-root host")
    runtime = Path("crates/aion-server")
    metadata = subprocess.run(["cargo", "metadata", "--manifest-path", runtime / "Cargo.toml",
                               "--locked", "--format-version", "1"],
                              capture_output=True, check=True, timeout=30)
    licenses = {pkg["name"]: pkg["license"] for pkg in json.loads(metadata.stdout)["packages"]
                if pkg["source"] is not None}
    check(licenses == json.loads((runtime / "review.json").read_text())["licenses"], licenses)
    with tempfile.TemporaryDirectory() as tmp:
        exercise_cart(tmp, args.evidence)
        project = Path(tmp) / "hello-api"
        subprocess.run([Path("target/debug/aion").resolve(), "new", project.name, "--template", "server", "--target", TARGET],
                       cwd=tmp, check=True, timeout=10)
        manifest = project / "aion.toml"
        text = manifest.read_text().replace("127.0.0.1:8080", "127.0.0.1:0")
        manifest.write_text(text.replace("grace_ms = 2000", "grace_ms = 500"))
        binary = build(project)
        denied = subprocess.run([binary, "--worker", "test"], cwd=project, input=ORDER,
                                capture_output=True, timeout=5)
        check(denied.returncode == 1 and not denied.stdout and
              json.loads(denied.stderr)["kind"] == "InvalidInput", denied)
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
        failed = subprocess.run([Path("target/debug/aion").resolve(), "test", project, "--target",
                                 TARGET, "--json"], capture_output=True, timeout=220)
        check(failed.returncode == 1 and not failed.stderr, failed)
        diagnostic = json.loads(failed.stdout)["diagnostics"][0]
        check(diagnostic["code"] == "E-SERVER-004" and "health" in diagnostic["message"], diagnostic)
        with socket.socket() as released:
            released.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
            released.bind(("127.0.0.1", port))
        print("Unhealthy handler blocked and listener released", flush=True)
        print("AION health change, custom path and SIGINT passed", flush=True)


if __name__ == "__main__":
    main()
