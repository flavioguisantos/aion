"""E41. Optional headless ext4 guest trial against the private NBD fixture."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import runpy
import selectors
import signal
import stat
import subprocess
import tempfile
import time


OLD = b"generation 1\n"
BOOT_LIMIT = 15
SERIAL_LIMIT = 64 * 1024

def initramfs(program):
    dirs = [(name, stat.S_IFDIR | 0o755, b"") for name in ("proc", "dev", "data")]
    files = [("init", stat.S_IFREG | 0o755, program.read_bytes())]
    archive = bytearray()
    for index, (name, mode, data) in enumerate(dirs + files + [("TRAILER!!!", 0, b"")], 1):
        label = name.encode("ascii") + b"\0"
        fields = (index, mode, 0, 0, 1, 0, len(data), 0, 0, 0, 0, len(label), 0)
        archive.extend(b"070701" + b"".join(f"{field:08x}".encode("ascii") for field in fields))
        archive.extend(label)
        archive.extend(b"\0" * (-len(archive) % 4))
        archive.extend(data)
        archive.extend(b"\0" * (-len(archive) % 4))
    return archive


def wait_for_marker(stream, mode):
    marker = f"AION E41 {mode} ready".encode("ascii")
    deadline = time.monotonic() + BOOT_LIMIT
    seen = bytearray()
    with selectors.DefaultSelector() as monitor:
        monitor.register(stream, selectors.EVENT_READ)
        while time.monotonic() < deadline and len(seen) < SERIAL_LIMIT:
            if not monitor.select(max(0, deadline - time.monotonic())):
                break
            chunk = os.read(stream.fileno(), 4096)
            if not chunk:
                break
            seen.extend(chunk)
            if marker in seen:
                return b"recovery complete" in seen
    raise RuntimeError(f"guest failed at {mode}: {seen[-4000:].decode(errors='replace')}")


def stop_guest(guest):
    guest.send_signal(signal.SIGSTOP)
    deadline = time.monotonic() + 3
    while time.monotonic() < deadline:
        state = os.waitid(os.P_PID, guest.pid, os.WSTOPPED | os.WEXITED | os.WNOHANG | os.WNOWAIT)
        if state is not None:
            if state.si_code == os.CLD_STOPPED and state.si_status == signal.SIGSTOP:
                return
            break
        time.sleep(0.01)
    raise RuntimeError("guest did not stop at the fixture barrier")


def run_guest(args, work, volume, mode, *, cut):
    with volume.attach() as endpoint:
        command = [str(args.qemu), "-accel", "tcg,thread=single", "-cpu", "max",
                   "-m", "384", "-smp", "1", "-display", "none", "-serial", "stdio",
                   "-monitor", "none", "-nodefaults", "-no-user-config", "-no-reboot",
                   "-nic", "none", "-bios", str(args.bios), "-L", str(args.firmware),
                   "-kernel", str(args.kernel), "-initrd", str(work / "initrd.cpio"),
                   "-append", f"console=ttyS0,115200 loglevel=7 rdinit=/init panic=1 aion={mode}",
                   "-drive", f"file=nbd:unix:{endpoint.path},format=raw,if=virtio,cache=writeback"]
        with subprocess.Popen(command, cwd=work, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT, start_new_session=True) as guest:
            try:
                recovered = wait_for_marker(guest.stdout, mode)
                stop_guest(guest)
                endpoint.fence()
            finally:
                guest.kill()
                guest.wait(timeout=5)
            if guest.returncode != -signal.SIGKILL:
                raise RuntimeError("guest death was not verified")
    if cut:
        volume.cut()
    return recovered


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for item in ("qemu", "kernel", "bios", "firmware"):
        parser.add_argument(f"--{item}", required=True, type=lambda value: Path(value).resolve(strict=True))
    args = parser.parse_args()
    if platform.system() != "Linux" or platform.machine() != "x86_64" or os.geteuid() == 0:
        raise SystemExit("Requires unprivileged Linux x86_64 in an isolated environment.")
    tests = Path(__file__).resolve().parent
    nbd = runpy.run_path(str(tests / "supervisor_nbd.py"))
    with tempfile.TemporaryDirectory(prefix="aion-guest-", dir="/tmp") as temp:
        work = Path(temp)
        source = work / "initial"
        source.mkdir()
        (source / "head").write_bytes(OLD)
        (source / "lock").touch()
        image = work / "volume.img"
        with image.open("xb") as disk:
            disk.truncate(nbd["SIZE"])
        subprocess.run(["mkfs.ext4", "-q", "-m", "0", "-b", "4096", "-E",
                        "lazy_itable_init=0,lazy_journal_init=0", "-d", str(source), str(image)],
                       check=True, cwd=work, timeout=10)
        program = work / "init"
        subprocess.run(["cc", "-std=c11", "-Wall", "-Wextra", "-Werror", "-O2", "-static",
                        str(tests / "supervisor_guest.c"), "-o", str(program)],
                       check=True, cwd=work, timeout=10)
        (work / "initrd.cpio").write_bytes(initramfs(program))
        results = []
        for mode, read, generation in (("abort", "read-old", 1), ("commit", "read-new", 2)):
            volume = nbd["Volume"](image.read_bytes())
            run_guest(args, work, volume, mode, cut=True)
            flushes = sum(row[1:3] == ["client", nbd["FLUSH"]] and row[-1] == 0
                          for row in volume.trace)
            if not flushes:
                raise RuntimeError("no completed guest flush was observed")
            journals = [run_guest(args, work, volume, read, cut=True),
                        run_guest(args, work, volume, read, cut=False)]
            discarded = [row[3] for row in volume.trace if row[1] == "cut"]
            results.append({"case": mode, "generations": [generation, generation],
                            "guest_flushes": flushes, "discarded_sectors": discarded,
                            "journal_recovery_reported": journals, "cuts": 2})
    print(json.dumps({"trial": "E41", "filesystem": "ext4", "backend": "private in-memory NBD",
                      "kernel_sha256": hashlib.sha256(args.kernel.read_bytes()).hexdigest(),
                      "results": results, "storage_qualified": False}))


if __name__ == "__main__":
    main()
