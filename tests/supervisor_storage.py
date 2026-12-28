"""E39. Synthetic writer fencing on Linux with a surviving kernel (ADR-0044)."""

from contextlib import contextmanager
from dataclasses import dataclass
from hashlib import sha256
import json
import multiprocessing
from multiprocessing.connection import Connection
import os
from pathlib import Path
import signal
import stat
import struct
import sys
import tempfile
from typing import NamedTuple

if sys.platform != "linux":
    raise SystemExit("Requires Linux with local ext4 storage.")

import fcntl
import resource


FRAME = struct.Struct(">8s16sQ8s")  # Version, fixture identity, generation, operation.
SIZE = FRAME.size + sha256().digest_size
CREATE = os.O_WRONLY | os.O_CREAT | os.O_EXCL
SPAWN = multiprocessing.get_context("spawn")
WAIT = 10


def check(condition, reason):
    if not condition:
        raise AssertionError(reason)


def identity(fd):
    info = os.fstat(fd)
    fields = Path(f"/proc/self/fdinfo/{fd}").read_text().splitlines()
    mount = next(line.split()[1] for line in fields if line.startswith("mnt_id:"))
    return mount, info.st_dev, info.st_ino


@contextmanager
def opened(name, flags=os.O_RDONLY, root=None):
    fd = os.open(name, flags | os.O_NOFOLLOW | os.O_NONBLOCK, 0o600, dir_fd=root)
    try:
        yield fd
    finally:
        os.close(fd)


def verify(fd, name, root=None):
    info = os.fstat(fd)
    key = identity(fd)
    expected = stat.S_IFDIR | 0o700 if root is None else stat.S_IFREG | 0o600
    check(info.st_uid == os.geteuid() and info.st_mode == expected, "owner or mode")
    entry = os.stat(name, dir_fd=root, follow_symlinks=False)
    check(os.path.samestat(info, entry), "replaced entry")
    if root is not None:
        check(info.st_nlink == 1 and key[:2] == identity(root)[:2], "alias")
    return key


@dataclass
class Store:
    path: str
    directory: tuple
    nonce: bytes
    lock: tuple | None = None
    substitute: tuple | None = None
    frozen: bool = False

    def image(self, generation, operation):
        frame = FRAME.pack(b"AION-E39", self.nonce, generation, operation)
        return frame + sha256(frame).digest()

    @contextmanager
    def open(self):
        with opened(self.path, os.O_DIRECTORY) as root:
            check(verify(root, self.path) == self.directory, "directory identity")
            yield root


def write(root, name, data):
    with opened(name, CREATE, root) as fd:
        key = verify(fd, name, root)
        check(os.write(fd, data) == len(data), "short write")
        os.fsync(fd)
        return key


class Snapshot(NamedTuple):
    identity: tuple
    data: bytes
    generation: int


def read(store, root, name="head"):
    with opened(name, root=root) as fd:
        key = verify(fd, name, root)
        data = os.read(fd, SIZE + 1)
        check(len(data) == SIZE, "image size")
        _, _, generation, operation = FRAME.unpack(data[:FRAME.size])
        check(data == store.image(generation, operation), "foreign or corrupt image")
        return Snapshot(key, data, generation)


def dispose(store):
    signal.alarm(20)
    check(not multiprocessing.active_children(), "unfenced child")
    with store.open() as root:
        names = set(os.listdir(root))
        locks = {"lock": store.substitute or store.lock}
        if store.substitute:
            locks["original"] = store.lock
        # Validate the complete inventory before unlinking any entry.
        for name in names:
            if name in locks:
                with opened(name, root=root) as fd:
                    check(verify(fd, name, root) == locks[name], "unidentified lock")
            else:
                check(name in {"head", "stage"}, "unexpected entry")
                read(store, root, name)
        for name in names:
            os.unlink(name, dir_fd=root)
    os.rmdir(store.path)
    check(not os.path.lexists(store.path), "fixture teardown")


@contextmanager
def fixture():
    with opened("/tmp", os.O_DIRECTORY) as parent:
        mount = identity(parent)[0]
        mounts = Path("/proc/self/mountinfo").read_bytes().splitlines()
        check(any(row.split()[0] == mount.encode() and b" - ext4 " in row for row in mounts),
              "requires ext4 on /tmp")
        nonce = os.urandom(16)
        path = tempfile.mkdtemp(prefix="aion-e39-", dir="/tmp")
        store = None
        try:
            with opened(path, os.O_DIRECTORY) as root:
                directory = verify(root, path)
                check(directory[0] == mount, "unexpected mount")
                store = Store(path, directory, nonce)
                with opened("lock", CREATE, root) as lock:
                    store.lock = verify(lock, "lock", root)
                    os.fsync(lock)
                write(root, "head", store.image(0, b"initial"))
                os.fsync(root)
            os.fsync(parent)
            yield store
        finally:
            try:
                check(store is not None, "directory not verified")
                dispose(store)
            except Exception as error:
                raise RuntimeError("fixture teardown unverified, quarantine leftovers") from error


def transaction(store, pipe, expected, operation, pause, orphan):
    def barrier(point):
        if point == pause:
            pipe.send(point)
            check(pipe.poll(3 * WAIT) and pipe.recv() == "resume", "barrier timeout")

    with store.open() as root, opened("lock", os.O_RDWR, root) as lock:
        if verify(lock, "lock", root) != store.lock:
            return "foreign-lock"
        if pause == "pre-lock":
            check(read(store, root).generation == expected, "delayed reader setup")
            barrier("pre-lock")
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            return "busy"
        check(verify(root, store.path) == store.directory, "root changed")
        check(verify(lock, "lock", root) == store.lock, "lock changed")
        _, current, generation = read(store, root)
        if generation != expected:
            return "stale"
        if orphan is not None:
            check(current == store.image(0, b"initial"), "wrong predecessor")
            check(read(store, root, "stage") == orphan, "unexpected orphan")
            os.unlink("stage", dir_fd=root)
            os.fsync(root)
        check(set(os.listdir(root)) == {"head", "lock"}, "unexpected stage")
        if operation is None:
            return current
        write(root, "stage", store.image(generation + 1, operation))
        barrier("before-rename")
        os.replace("stage", "head", src_dir_fd=root, dst_dir_fd=root)
        barrier("before-directory-sync")
        os.fsync(root)
        barrier("before-reply")
        return "committed"


def child(pipe, store, *args):
    with pipe:
        try:
            pipe.send(transaction(store, pipe, *args))
        except Exception as error:
            pipe.send(type(error).__name__)
            raise SystemExit(1)


@dataclass
class Actor:
    process: multiprocessing.Process
    pipe: Connection

    def expect(self, expected):
        check(self.pipe.poll(WAIT), "missing child response")
        actual = self.pipe.recv()
        check(actual == expected, f"unexpected {actual}" if isinstance(actual, str)
              else "image mismatch")

    def reap(self, code):
        self.process.join(WAIT)
        check(self.process.exitcode == code, "child exit status")

    def finish(self, expected):
        self.expect(expected)
        self.reap(0)

    def kill(self):
        self.process.kill()
        self.reap(-signal.SIGKILL)


class Quarantined(Exception):
    """The controller cannot start another mutation after a lost reply."""


@contextmanager
def actor(store, expected, operation=None, pause=None, orphan=None):
    if store.frozen and (operation is not None or orphan is not None):
        raise Quarantined
    parent, remote = SPAWN.Pipe()
    process = SPAWN.Process(target=child, args=(remote, store, expected, operation, pause, orphan))
    with parent, remote:
        process.start()
        remote.close()
        worker = Actor(process, parent)
        try:
            if pause:
                worker.expect(pause)
            yield worker
        finally:
            if process.is_alive():
                worker.kill()
            process.close()


def request(store, result, expected=0, operation=None, orphan=None):
    with actor(store, expected, operation, orphan=orphan) as worker:
        worker.finish(result)


def competition(store):
    with actor(store, 0, b"stale", "pre-lock") as delayed:
        with actor(store, 0, b"winner", "before-rename") as owner:
            with store.open() as root:
                old, stage = read(store, root), read(store, root, "stage")
                check(old.data == store.image(0, b"initial"), "premature publication")
                check(stage.data == store.image(1, b"winner"), "wrong stage")
                request(store, "busy", operation=b"rival")
                check(old == read(store, root) and stage == read(store, root, "stage"),
                      "contender mutated state")
            owner.pipe.send("resume")
            owner.finish("committed")
        delayed.pipe.send("resume")
        delayed.finish("stale")
    request(store, store.image(1, b"winner"), 1)
    return {"case": "competition", "contender": "busy", "owner": "committed",
            "delayed": "stale", "verified_generation": 1}


def abort(store):
    with actor(store, 0, b"aborted", "before-rename") as writer:
        with store.open() as root:
            orphan = read(store, root, "stage")
            check(orphan.data == store.image(1, b"aborted"), "wrong orphan")
        writer.kill()
    request(store, store.image(0, b"initial"), orphan=orphan)
    request(store, "committed", operation=b"fresh")
    request(store, "stale", operation=b"aborted")
    request(store, store.image(1, b"fresh"), 1)
    return {"case": "before-rename", "writer": "SIGKILL", "result": "aborted",
            "verified_generation": 0, "fresh_commit": 1, "delayed": "stale",
            "verified_after_restart": 1}


def lost_reply(store, point):
    with actor(store, 0, b"lost", point) as writer:
        store.frozen = True
        writer.kill()
    request(store, store.image(1, b"lost"), 1)
    try:
        request(store, "committed", 1, b"retry")
    except Quarantined:
        synced = point == "before-reply"
        return {"case": point, "writer": "SIGKILL", "directory_sync_completed": synced,
                "controller": "committed" if synced else "unknown", "caller": "unknown",
                "visible_after_restart": 1, "writes": "quarantined"}
    raise AssertionError("write after uncertainty")


def replacement(store):
    with store.open() as root:
        os.rename("lock", "original", src_dir_fd=root, dst_dir_fd=root)
        store.substitute = write(root, "lock", b"")
    request(store, "foreign-lock", operation=b"bad-lock")
    with store.open() as root:
        check(read(store, root).data == store.image(0, b"initial"), "foreign lock write")
        check(set(os.listdir(root)) == {"lock", "original", "head"}, "unexpected staging")
    return {"case": "replacement", "result": "foreign-lock", "verified_generation": 0}


def timeout(*_):
    raise TimeoutError("trial deadline")


def main():
    check(os.geteuid() != 0 and os.uname().machine == "x86_64", "requires unprivileged x86_64")
    os.umask(0o077)
    for kind, limit in [(resource.RLIMIT_CPU, 30), (resource.RLIMIT_AS, 256 << 20),
                        (resource.RLIMIT_FSIZE, 64 << 10), (resource.RLIMIT_CORE, 0)]:
        soft, _ = resource.getrlimit(kind)
        value = limit if soft == resource.RLIM_INFINITY else min(limit, soft)
        resource.setrlimit(kind, (value, value))
    signal.signal(signal.SIGALRM, timeout)
    results = []
    for test, *args in [(competition,), (abort,), (lost_reply, "before-directory-sync"),
                        (lost_reply, "before-reply"), (replacement,)]:
        signal.alarm(90)
        with fixture() as store:
            results.append(test(store, *args))
        signal.alarm(0)
    print(json.dumps({"trial": "E39", "kernel": os.uname().release, "filesystem": "ext4",
                      "failure_domain": "writer process", "cold_recovery_tested": False,
                      "results": results, "cleanup": "ok"}))


if __name__ == "__main__":
    main()
