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
from server_http import ARCH, TARGET, check, cli


APP = "aion-server"
NAMESPACE = "aion-e19"
PORT = 18080
PATHS = ("/alive", "/accepting", "/started")
REPLICAS = 3
NODE_IMAGE = "kindest/node:v1.35.0@sha256:452d707d4862f52530247495d180205e029056831160e22870e37e3f6c1ac31f"


def invoke(*args, stdin=None, timeout=30, cwd=None):
    result = subprocess.run(args, input=stdin, text=True, capture_output=True, timeout=timeout, cwd=cwd)
    check(result.returncode == 0, (args, result.stdout, result.stderr))
    return result.stdout


def install_bundle(root):
    project = root / "hello-api"
    invoke(Path("target/debug/aion").resolve(), "new", project.name, "--template", "server",
           "--target", TARGET, cwd=root)
    manifest = project / "aion.toml"
    source = manifest.read_text()
    source = source.replace("127.0.0.1:8080", f"127.0.0.1:{PORT}")
    source = source.replace('grace_ms = 2000', 'grace_ms = 2250')
    for old, new in zip(("/healthz", "/readyz", "/startupz"), PATHS):
        source = source.replace(old, new)
    manifest.write_text(source + "pod_ipv4 = true\n")
    cli("lock", project)
    audit = json.loads(cli("audit", project, "--json"))
    check(audit["capabilities"]["pod_ipv4"] is True, audit)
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
    check(objects["Service"]["spec"]["ports"][0]["port"] == PORT, objects["Service"])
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


def lifecycle(root, archive):
    check(os.environ.get("GITHUB_ACTIONS") == "true", "Use an isolated hosted runner")
    cluster = f"aion-e19-{os.getpid()}"
    node = f"{cluster}-control-plane"
    kubeconfig = root / "kubeconfig"

    def on_node(*args, **kwargs):
        return invoke("docker", "exec", "-i", node, *args, **kwargs)

    def kubectl(*args, **kwargs):
        return on_node("kubectl", "--kubeconfig=/etc/kubernetes/admin.conf",
                       f"--namespace={NAMESPACE}", *args, **kwargs)

    def get(*args):
        return json.loads(kubectl("get", *args, "-o", "json"))

    document = archive.with_name("kubernetes.json")
    bundle = document.read_text()
    logs = {}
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
            # Keep the terminating Pod records available for exit status and log collection.
            kubectl("patch", "pod", name, "--type=merge", "-p",
                    '{"metadata":{"finalizers":["aion.dev/collect-test-logs"]}}')

        service_ip = get("service", APP)["spec"]["clusterIP"]
        for path in PATHS:
            response = on_node("curl", "-q",
                               "--retry", "3", "--retry-connrefused", "--max-time", "3",
                               "--fail", "--silent", "--show-error", f"http://{service_ip}:{PORT}{path}")
            check(json.loads(response) == {"status": "ok"}, response)
        kubectl("scale", f"deployment/{APP}", "--replicas=0")
        for name in logs:
            result = eventually(
                lambda: get("pod", name)["status"]["containerStatuses"][0]["state"],
                lambda state: "terminated" in state,
            )["terminated"]
            check(result["exitCode"] == 0 and result["reason"] == "Completed", result)
            logs[name] = [json.loads(line) for line in kubectl("logs", name).splitlines()]
            check([line["event"] for line in logs[name]] == ["listening", "draining", "stopped"], logs[name])

        print("kind validated three replicas, Service traffic, cgroup v2 bounds and SIGTERM", flush=True)
        return {"replicas": len(pods), "ready_endpoints": sorted(addresses), "cgroups": limits, "logs": logs}
    except (AssertionError, subprocess.TimeoutExpired, KeyError, ValueError):
        diagnostic = subprocess.run(
            ["docker", "exec", node, "kubectl", "--kubeconfig=/etc/kubernetes/admin.conf",
             f"--namespace={NAMESPACE}", "describe", "pods"], timeout=15, check=False,
        )
        print(f"Pod diagnostics exit code {diagnostic.returncode}", flush=True)
        raise
    finally:
        invoke("kind", "delete", "cluster", "--name", cluster, "--kubeconfig", kubeconfig, timeout=90)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--kind", action="store_true")
    parser.add_argument("--evidence", type=Path)
    args = parser.parse_args()
    check(os.geteuid() != 0, "Use an isolated non-root Linux host")
    with tempfile.TemporaryDirectory(prefix="aion-e19-") as temporary:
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
