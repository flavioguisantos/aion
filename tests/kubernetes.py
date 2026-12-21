"""Package an opted-in server and verify its lifecycle on an isolated kind runner."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time

from oci import inspect_image
from server_http import ARCH, ORDER, TARGET, check, cli, metrics_snapshot


APP = "aion-server"
NAMESPACE = "aion-e20"
PORT = 18080
METRICS_PORT = 19100
PATHS = ("/alive", "/accepting", "/started")
REPLICAS = 3
NODE_IMAGE = "kindest/node:v1.35.0@sha256:452d707d4862f52530247495d180205e029056831160e22870e37e3f6c1ac31f"


def invoke(*args, stdin=None, timeout=30, cwd=None):
    result = subprocess.run(args, input=stdin, text=True, capture_output=True, timeout=timeout, cwd=cwd)
    check(result.returncode == 0, (args, result.stdout, result.stderr))
    return result.stdout


def install_bundle(root):
    project = root / "hello-api"
    invoke(Path("target/debug/aion").resolve(), "new", project.name, "--template", "cart-server",
           "--target", TARGET, cwd=root)
    manifest = project / "aion.toml"
    source = manifest.read_text()
    source = source.replace("127.0.0.1:8080", f"127.0.0.1:{PORT}")
    source = source.replace('grace_ms = 2000', 'grace_ms = 2250')
    for old, new in zip(("/healthz", "/readyz", "/startupz"), PATHS):
        source = source.replace(old, new)
    metrics_address = f"127.0.0.1:{METRICS_PORT}"
    manifest.write_text(source + f'pod_ipv4 = true\nmetrics_listen = "{metrics_address}"\n')
    cli("lock", project)
    audit = json.loads(cli("audit", project, "--json"))
    check(audit["capabilities"]["pod_ipv4"] is True
          and audit["capabilities"]["metrics_listen"] == metrics_address, audit)
    bundle = json.loads(cli("package", "kubernetes", project, "--product", "server", "--arch", ARCH, "--json"))
    report = bundle["oci"]
    archive = project / report["archive"]
    manifest_file = project / bundle["manifest"]
    check(manifest_file == archive.with_name("kubernetes.json")
          and bundle["manifest_sha256"] == sha256(manifest_file.read_bytes()).hexdigest(), bundle)
    check(json.loads(archive.with_name("kubernetes-report.json").read_bytes()) == bundle, bundle)
    check(report["lock_sha256"] == sha256((project / "aion.lock").read_bytes()).hexdigest(), report)
    binary = root / "server"
    binary.write_bytes(inspect_image(archive.read_bytes(), report))
    binary.chmod(0o555)
    for invalid_ip in (None, "", "not-an-ip", "0.0.0.0", "127.0.0.1", "224.0.0.1", "255.255.255.255"):
        env = {} if invalid_ip is None else {"AION_POD_IP": invalid_ip}
        result = subprocess.run([binary, "--pod"], env=env, capture_output=True, timeout=3)
        check(result.returncode == 1 and json.loads(result.stderr)
              == {"event": "server_error", "kind": "InvalidInput"}, result)
    document = json.loads(manifest_file.read_text())
    objects = {item["kind"]: item for item in document["items"]}
    check(set(objects) == {"Deployment", "Service", "ServiceAccount", "NetworkPolicy"}, objects)
    deployment = objects["Deployment"]["spec"]
    pod = deployment["template"]["spec"]
    container, = pod["containers"]
    check(deployment["replicas"] == REPLICAS and pod["terminationGracePeriodSeconds"] == 8, deployment)
    check(container["image"] == f"docker.io/library/{report['tag']}"
          and container["imagePullPolicy"] == "Never", container)
    for probe, path in zip(("livenessProbe", "readinessProbe", "startupProbe"), PATHS):
        check(container[probe]["httpGet"] == {"port": "http", "path": path}, container[probe])
    check([p["port"] for p in objects["Service"]["spec"]["ports"]] == [PORT], objects["Service"])
    check([p["containerPort"] for p in container["ports"]] == [PORT], container)
    ingress, = objects["NetworkPolicy"]["spec"]["ingress"]
    check(ingress["ports"] == [{"port": PORT, "protocol": "TCP"}], ingress)
    print("Locked OCI package, generated manifests and Pod address guards passed", flush=True)
    return archive


def eventually(operation, accepted, seconds=25):
    deadline = time.monotonic() + seconds
    while True:
        result = operation()
        if accepted(result):
            return result
        check(time.monotonic() < deadline, result)
        time.sleep(0.5)


def parse_logs(raw):
    try:
        return [json.loads(line) for line in raw.splitlines()]
    except json.JSONDecodeError:
        return []


def collect_shutdown_logs(kubectl, name, listening, streamed):
    def complete(events):
        if len(events) != 3 or events[0] != listening or events[2] != {"event": "stopped"}:
            return False
        draining = events[1]
        return (isinstance(draining, dict) and draining.get("event") == "draining"
                and type(draining.get("active")) is int and draining["active"] >= 0)

    def snapshot():
        followed = streamed.read_text(errors="replace")
        events = parse_logs(followed)
        if complete(events):
            return {"events": events}
        diagnostic = {"pod": name, "followed": followed}
        try:
            raw = kubectl("logs", name, "--container=server", timeout=5)
        except AssertionError as error:
            return {**diagnostic, "kubectl_error": str(error)}
        except subprocess.TimeoutExpired as error:
            return {**diagnostic, "kubectl_error": str(error), "stdout": error.stdout, "stderr": error.stderr}
        return {**diagnostic, "snapshot": raw, "events": parse_logs(raw)}

    return eventually(snapshot, lambda result: complete(result.get("events", [])))["events"]


def verify_metrics(on_node, node, pid, pod_ip):
    curl = ("curl", "-q", "--noproxy", "*", "--silent", "--show-error", "--max-time", "3")
    in_pod_network = ("nsenter", "--target", str(pid), "--net")

    def scrape():
        result = on_node(*in_pod_network, *curl, "--fail",
                         "--write-out", "\n%{content_type}", f"http://127.0.0.1:{METRICS_PORT}/metrics")
        body, content_type = result.rsplit("\n", 1)
        return body, metrics_snapshot(body, content_type)

    forbidden = subprocess.run(["docker", "exec", node, *in_pod_network, *curl,
                                f"http://{pod_ip}:{METRICS_PORT}/metrics"],
                               capture_output=True, timeout=10)
    check(forbidden.returncode == 7 and not forbidden.stdout, forbidden)
    before_body, before = scrape()
    for _ in range(2):
        quote = on_node(*curl, "--fail", "--header", "Content-Type: application/json",
                        "--data-binary", ORDER.decode(), f"http://{pod_ip}:{PORT}/cart/quote")
        check(json.loads(quote) == {"total_cents": 375}, quote)
    unknown = on_node(*curl, "--write-out", "\n%{http_code}", f"http://{pod_ip}:{PORT}/metrics")
    body, status = unknown.rsplit("\n", 1)
    check(status == "404" and json.loads(body) == {"error": "not_found"}, unknown)
    after_body, after = scrape()
    delta = {key: value - before["responses"][key] for key, value in after["responses"].items()}
    check(delta == {"1xx": 0, "2xx": 2, "3xx": 0, "4xx": 1, "5xx": 0}, (before, after))
    return {"pod_ip": pod_ip, "pod_ip_metrics_curl_exit": forbidden.returncode,
            "response_delta": delta, "before": before_body, "after": after_body}


def lifecycle(root, archive):
    check(os.environ.get("GITHUB_ACTIONS") == "true", "Use an isolated hosted runner")
    cluster = f"aion-e20-{os.getpid()}"
    node = f"{cluster}-control-plane"
    kubeconfig = root / "kubeconfig"

    def on_node(*args, **kwargs):
        return invoke("docker", "exec", "-i", node, *args, **kwargs)

    def kubectl_command(*args):
        return ("docker", "exec", "-i", node, "kubectl", "--kubeconfig=/etc/kubernetes/admin.conf",
                f"--namespace={NAMESPACE}", *args)

    def kubectl(*args, **kwargs):
        return invoke(*kubectl_command(*args), **kwargs)

    def get(*args):
        return json.loads(kubectl("get", *args, "-o", "json"))

    document = archive.with_name("kubernetes.json")
    bundle = document.read_text()
    logs = {}
    streams = {}
    check(cluster not in invoke("kind", "get", "clusters").splitlines(), cluster)
    try:
        invoke("kind", "create", "cluster", "--name", cluster, "--image", NODE_IMAGE,
               "--kubeconfig", kubeconfig, "--wait", "120s", timeout=240)
        invoke("kind", "load", "image-archive", archive, "--name", cluster, timeout=90)
        kubectl("create", "namespace", NAMESPACE)
        kubectl("label", "namespace", NAMESPACE,
                "pod-security.kubernetes.io/enforce=restricted",
                "pod-security.kubernetes.io/enforce-version=v1.35")
        kubectl("apply", "--dry-run=server", "--validate=strict", "-f", "-", stdin=bundle)
        kubectl("apply", "--validate=strict", "-f", "-", stdin=bundle)
        kubectl("rollout", "status", f"deployment/{APP}", "--timeout=120s", timeout=135)
        pods = get("pods", "-l", f"app.kubernetes.io/name={APP}")["items"]
        check(len(pods) == REPLICAS, pods)
        addresses = {pod["status"]["podIP"] for pod in pods}
        check(len(addresses) == REPLICAS, addresses)

        def ready_addresses(slices):
            return {
                address
                for item in slices["items"] for end in item["endpoints"]
                if end["conditions"].get("ready")
                for address in end["addresses"]
            }

        eventually(lambda: get("endpointslices", "-l", f"kubernetes.io/service-name={APP}"),
                   lambda slices: ready_addresses(slices) == addresses)
        limits = {}
        metrics = {}
        for pod in pods:
            name = pod["metadata"]["name"]
            state, = pod["status"]["containerStatuses"]
            check(state["ready"] and state["started"] and state["restartCount"] == 0, state)
            container, = pod["spec"]["containers"]
            check(container["resources"] == {
                "requests": {"cpu": "25m", "memory": "16Mi"},
                "limits": {"cpu": "100m", "memory": "64Mi"},
            }, container["resources"])
            container_id = state["containerID"].removeprefix("containerd://")
            pid = int(json.loads(on_node("crictl", "inspect", container_id))["info"]["pid"])
            membership = on_node("cat", f"/proc/{pid}/cgroup").strip()
            check(membership.startswith("0::/"), membership)
            cgroup = "/sys/fs/cgroup" + membership[3:]
            cpu = on_node("cat", f"{cgroup}/cpu.max").split()
            memory = int(on_node("cat", f"{cgroup}/memory.max"))
            check(int(cpu[0]) * 10 == int(cpu[1]) and memory == 64 * 1024**2, (cpu, memory))
            limits[name] = {"cpu_max": " ".join(cpu), "memory_max": memory}
            logs[name] = [json.loads(line) for line in kubectl("logs", name).splitlines()]
            check(logs[name] == [{"event": "listening", "address": f"{pod['status']['podIP']}:{PORT}"}],
                  logs[name])
            metrics[name] = verify_metrics(on_node, node, pid, pod["status"]["podIP"])
            # Keep the terminating Pod records available for exit status and log collection.
            kubectl("patch", "pod", name, "--type=merge", "-p",
                    '{"metadata":{"finalizers":["aion.dev/collect-test-logs"]}}')

        service_ip = get("service", APP)["spec"]["clusterIP"]
        for path in PATHS:
            response = on_node("curl", "-q",
                               "--retry", "3", "--retry-connrefused", "--max-time", "3",
                               "--fail", "--silent", "--show-error", f"http://{service_ip}:{PORT}{path}")
            check(json.loads(response) == {"status": "ok"}, response)
        for name, initial in logs.items():
            # Start following while the container and its log file are still available.
            captured = root / f"{name}.log"
            with captured.open("wb") as output:
                collector = subprocess.Popen(kubectl_command("logs", name, "--follow", "--container=server"),
                                             stdin=subprocess.DEVNULL, stdout=output)
            streams[name] = collector, captured
            eventually(lambda: captured.read_text(errors="replace"), lambda raw: parse_logs(raw) == initial)
        kubectl("scale", f"deployment/{APP}", "--replicas=0")
        for name in logs:
            result = eventually(
                lambda: get("pod", name)["status"]["containerStatuses"][0]["state"],
                lambda state: "terminated" in state,
            )["terminated"]
            check(result["exitCode"] == 0 and result["reason"] == "Completed", result)
            logs[name] = collect_shutdown_logs(kubectl, name, logs[name][0], streams[name][1])

        print("kind validated three replicas, Service traffic, per-Pod metrics, cgroup v2 bounds and SIGTERM", flush=True)
        return {"replicas": len(pods), "ready_endpoints": sorted(addresses), "cgroups": limits, "logs": logs,
                "metrics": metrics}
    except (AssertionError, subprocess.TimeoutExpired, KeyError, ValueError):
        diagnostic = subprocess.run(
            ["docker", "exec", node, "kubectl", "--kubeconfig=/etc/kubernetes/admin.conf",
             f"--namespace={NAMESPACE}", "describe", "pods"], timeout=15, check=False,
        )
        print(f"Pod diagnostics exit code {diagnostic.returncode}", flush=True)
        raise
    finally:
        try:
            invoke("kind", "delete", "cluster", "--name", cluster, "--kubeconfig", kubeconfig, timeout=90)
        finally:
            for collector, _ in streams.values():
                if collector.poll() is None:
                    collector.kill()
                collector.wait(timeout=5)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--kind", action="store_true")
    parser.add_argument("--evidence", type=Path)
    args = parser.parse_args()
    check(os.geteuid() != 0, "Use an isolated non-root Linux host")
    with tempfile.TemporaryDirectory(prefix="aion-e20-") as temporary:
        root = Path(temporary)
        archive = install_bundle(root)
        proof = lifecycle(root, archive) if args.kind else None
        if args.evidence:
            args.evidence.mkdir()
            for filename in ("kubernetes.json", "kubernetes-report.json", "report.json", "sbom.cdx.json"):
                shutil.copyfile(archive.with_name(filename), args.evidence / filename)
            if proof is not None:
                (args.evidence / "kind.json").write_text(json.dumps(proof, indent=2) + "\n")


if __name__ == "__main__":
    main()
