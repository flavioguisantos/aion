"""E41. Single-client Unix NBD fixture and socket calibration for ADR-0044."""

from contextlib import contextmanager
import json
import os
import socket
import struct
import tempfile
import threading
import time


SIZE = 64 * 1024 * 1024
SECTOR = 512
MAX_IO = 1024 * 1024
ZERO = bytes(SECTOR)
BASELINE, VOLATILE, FORCED = SIZE, SIZE + SECTOR, SIZE + 2 * SECTOR
WAIT = 10

# Fixed newstyle, no zero padding. One unnamed export with flush and FUA.
HELLO = b"NBDMAGICIHAVEOPT\x00\x03"
OPTION = struct.Struct(">8sII")
OPTION_REPLY = struct.Struct(">QIII")
OPTION_MAGIC = 0x3E889045565A9
EXPORT_NAME, ABORT, LIST, INFO, GO = 1, 2, 3, 6, 7
ACK, SERVER, REP_INFO = 1, 2, 3
UNSUPPORTED, INVALID, UNKNOWN, NEED_BLOCK_SIZE = (0x80000000 + n for n in (1, 3, 6, 8))
EXPORT = struct.pack(">HQH", 0, SIZE, 1 | 4 | 8)
BLOCK_SIZE = struct.pack(">HIII", 3, SECTOR, 4096, MAX_IO)
REQUEST = struct.Struct(">IHHQQI")
REPLY = struct.Struct(">IIQ")
REQUEST_MAGIC, REPLY_MAGIC = 0x25609513, 0x67446698
READ, WRITE, DISC, FLUSH = 0, 1, 2, 3
FUA = 1
EINVAL, ENOSPC, EOVERFLOW = 22, 28, 75


def check(condition, reason):
    if not condition:
        raise AssertionError(reason)


def receive(peer, size, deadline):
    data = bytearray()
    while len(data) < size:
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            raise TimeoutError("NBD time limit")
        peer.settimeout(min(WAIT, remaining))
        chunk = peer.recv(size - len(data))
        if not chunk:
            raise EOFError("incomplete NBD frame")
        data.extend(chunk)
    return bytes(data)


def negotiate(peer, deadline):
    peer.sendall(HELLO)
    flags, = struct.unpack(">I", receive(peer, 4, deadline))
    check(flags in (1, 3), "expected fixed newstyle")
    for _ in range(16):
        magic, option, size = OPTION.unpack(receive(peer, OPTION.size, deadline))
        check(magic == b"IHAVEOPT" and size <= 4096, "bad option frame")
        body = receive(peer, size, deadline)

        def reply(kind, data=b""):
            header = OPTION_REPLY.pack(OPTION_MAGIC, option, kind, len(data))
            peer.sendall(header + data)

        if option == EXPORT_NAME:
            # A client must agree to our non-default size limits via GO.
            raise ValueError("block size negotiation required")
        if option == ABORT:
            reply(ACK)
            return False
        if option == LIST and not body:
            reply(SERVER, bytes(4))
            reply(ACK)
        elif option in (INFO, GO):
            if len(body) < 6:
                reply(INVALID)
                continue
            name_size, = struct.unpack_from(">I", body)
            if name_size > len(body) - 6:
                reply(INVALID)
                continue
            count, = struct.unpack_from(">H", body, 4 + name_size)
            if size != 6 + name_size + 2 * count:
                reply(INVALID)
            elif name_size:
                reply(UNKNOWN)
            else:
                reply(REP_INFO, EXPORT)
                reply(REP_INFO, BLOCK_SIZE)
                if 3 not in struct.unpack(f">{count}H", body[6:]):
                    reply(NEED_BLOCK_SIZE)
                    continue
                reply(ACK)
                if option == GO:
                    return True
        else:
            reply(INVALID if option == LIST else UNSUPPORTED)
    raise ValueError("option count limit")


class Volume:
    """Sparse RAM sectors. Only the stable map survives a device cache cut."""

    def __init__(self, initial_image=None):
        self._stable = {}
        if initial_image is not None:
            if type(initial_image) is not bytes or len(initial_image) != SIZE:
                raise ValueError("expected exactly 64 MiB of immutable fixture bytes")
            for offset in range(0, SIZE, SECTOR):
                sector = initial_image[offset:offset + SECTOR]
                if sector != ZERO:
                    self._stable[offset] = sector
        self._dirty = {}
        self._lock = threading.Lock()
        self._state = "ready"
        self._round = 0
        self.trace = []
        self._probe(WRITE, BASELINE, b"B" * SECTOR)
        self._probe(FLUSH, 0)

    def _event(self, *fields):
        check(len(self.trace) < 768, "trace limit")
        row = [len(self.trace) + 1, *fields]
        self.trace.append(row)
        return row

    def _io(self, command, flags, offset, length, data, *, probe=False):
        # Negotiated FUA must be accepted even on operations that write nothing.
        if flags & ~FUA:
            return EINVAL, b""
        if command == FLUSH and offset == length == 0:
            self._stable.update(self._dirty)
            self._dirty.clear()
            return 0, b""
        if command not in (READ, WRITE) or offset % SECTOR or length % SECTOR or not length:
            return EINVAL, b""
        if length > MAX_IO:
            return EOVERFLOW, b""
        if probe:
            check(offset in (BASELINE, VOLATILE, FORCED) and length == SECTOR, "probe range")
        elif offset + length > SIZE:
            return ENOSPC if command == WRITE else EINVAL, b""
        blocks = range(offset, offset + length, SECTOR)
        if command == READ:
            return 0, b"".join(self._dirty.get(i, self._stable.get(i, ZERO)) for i in blocks)
        check(len(data) == length, "short payload")
        for i in blocks:
            sector = data[i - offset:i - offset + SECTOR]
            if flags & FUA:
                self._dirty.pop(i, None)
                self._stable[i] = sector
            else:
                self._dirty[i] = sector
        return 0, b""

    def _probe(self, command, offset, data=b"", flags=0):
        length = 0 if command == FLUSH else SECTOR
        row = self._event("probe", command, flags, offset, length)
        status, body = self._io(command, flags, offset, length, data, probe=True)
        check(status == 0, "probe failed")
        row.append(status)
        return body

    def _claim(self, expected):
        with self._lock:
            if self._state != expected:
                raise RuntimeError("volume unavailable")
            # Any exception before verified teardown or recovery forbids reuse.
            self._state = "quarantined"

    @contextmanager
    def attach(self):
        """Yield a fresh private socket for one client. Call fence before exit."""
        self._claim("ready")
        self._event("attach")
        with tempfile.TemporaryDirectory(prefix="aion-nbd-", dir="/tmp") as root:
            with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as listener:
                path = os.path.join(root, "volume")
                listener.bind(path)
                listener.listen(1)
                listener.settimeout(WAIT)
                endpoint = Endpoint(self, path, listener)
                try:
                    yield endpoint
                finally:
                    endpoint._stop()
                check(endpoint.fenced, "missing explicit fence")
        self._event("detached")
        with self._lock:
            self._state = "fenced"

    def cut(self):
        """Run the private controls and discard every dirty sector after detach."""
        self._claim("fenced")
        self._round += 1
        check(self._round <= 2, "cut count limit")
        marker = bytes([self._round]) * SECTOR
        self._probe(WRITE, VOLATILE, marker)
        self._probe(WRITE, FORCED, marker, FUA)
        check(self._probe(READ, VOLATILE) == marker, "missing volatile probe")
        self._event("cut", self._round, len(self._dirty))
        self._dirty.clear()
        check(self._probe(READ, VOLATILE) == ZERO, "surviving volatile probe")
        check(self._probe(READ, BASELINE) == b"B" * SECTOR, "lost baseline")
        check(self._probe(READ, FORCED) == marker, "lost FUA")
        with self._lock:
            self._state = "ready"


class Endpoint:
    """Serialize admission and completion with the fence. Never queue a write."""

    def __init__(self, volume, path, listener):
        self.path = path
        self.fenced = False
        self._volume = volume
        self._gate = threading.Lock()
        self._stopped = False
        self._peer = None
        self._ready = False
        self._error = None
        self._receiving = threading.Event()
        self._worker = threading.Thread(target=self._serve, args=(listener,))
        self._worker.start()

    def _serve(self, listener):
        try:
            with listener.accept()[0] as peer:
                listener.close()
                peer.settimeout(WAIT)
                deadline = time.monotonic() + 120
                with self._gate:
                    if self._stopped:
                        return
                    self._peer = peer
                try:
                    if negotiate(peer, deadline):
                        self._ready = True
                        self._transmit(peer, deadline)
                finally:
                    with self._gate:
                        self._peer = None
        except BaseException as error:
            self._error = error

    def _transmit(self, peer, deadline):
        while True:
            try:
                frame = receive(peer, REQUEST.size, deadline)
            except EOFError:
                if self._stopped:
                    return
                raise
            magic, flags, command, cookie, offset, length = REQUEST.unpack(frame)
            check(magic == REQUEST_MAGIC, "bad request magic")
            with self._gate:
                if self._stopped:
                    return
                row = self._volume._event("client", command, flags, offset, length)
            data = b""
            if command == WRITE:
                check(length <= MAX_IO, "oversized write")
                self._receiving.set()
                try:
                    data = receive(peer, length, deadline)
                except EOFError:
                    if not self._stopped:
                        raise
                finally:
                    self._receiving.clear()
            with self._gate:
                if self._stopped:
                    row.append("fenced")
                    return
                if command == DISC:
                    check(offset == length == 0 and flags in (0, FUA), "bad disconnect")
                    row.append("closed")
                    return
                status, body = self._volume._io(command, flags, offset, length, data)
                peer.sendall(REPLY.pack(REPLY_MAGIC, status, cookie) + body)
                row.append(status)

    def _stop(self):
        with self._gate:
            if not self._stopped:
                self._stopped = True
                if self._peer is not None:
                    self._peer.shutdown(socket.SHUT_RDWR)
        self._worker.join(WAIT + 1)
        check(not self._worker.is_alive(), "NBD worker survived")

    def fence(self):
        self._stop()
        if self._error:
            raise self._error
        check(self._ready and not self.fenced, "invalid fence")
        self._volume._event("fence")
        self.fenced = True


class Client:
    """Small calibration peer. Every data operation goes through the socket."""

    def __init__(self, peer, path):
        self.peer = peer
        self.deadline = time.monotonic() + 30
        self.cookie = 0
        peer.settimeout(WAIT)
        peer.connect(path)
        check(self.read(18) == HELLO, "greeting")
        peer.sendall(struct.pack(">I", 3))
        self.option(8, b"", [(UNSUPPORTED, b"")])  # Structured replies.
        self.option(LIST, b"", [(SERVER, bytes(4)), (ACK, b"")])
        self.option(GO, bytes(5), [(INVALID, b"")])
        self.option(GO, struct.pack(">I1sH", 1, b"x", 0), [(UNKNOWN, b"")])
        info = [(REP_INFO, struct.pack(">HQH", 0, 67108864, 13)),
                (REP_INFO, struct.pack(">HIII", 3, 512, 4096, 1048576))]
        self.option(GO, bytes(6), info + [(NEED_BLOCK_SIZE, b"")])
        for option in (INFO, GO):
            self.option(option, struct.pack(">IHH", 0, 1, 3), info + [(ACK, b"")])

    def read(self, size):
        return receive(self.peer, size, self.deadline)

    def option(self, code, body, replies):
        self.peer.sendall(OPTION.pack(b"IHAVEOPT", code, len(body)) + body)
        for kind, data in replies:
            expected = OPTION_MAGIC, code, kind, len(data)
            check(OPTION_REPLY.unpack(self.read(OPTION_REPLY.size)) == expected, "option reply")
            check(self.read(len(data)) == data, "option body")

    def request(self, command, offset=0, length=0, *, flags=0, data=b"", error=0):
        self.cookie += 1
        header = REQUEST.pack(REQUEST_MAGIC, flags, command, self.cookie, offset, length)
        self.peer.sendall(header + data)
        if command == DISC:
            check(self.peer.recv(1) == b"", "disconnect reply")
            return
        reply = REPLY.unpack(self.read(REPLY.size))
        check(reply == (REPLY_MAGIC, error, self.cookie), "wrong status or cookie")
        if command == READ and not error:
            return self.read(length)


@contextmanager
def unavailable():
    try:
        yield
    except RuntimeError as error:
        check(str(error) == "volume unavailable", "unexpected refusal")
    else:
        raise AssertionError("unsafe volume access")


def exercise(endpoint, client):
    request = client.request
    check(request(READ, 0, 3 * SECTOR) == ZERO * 3, "fresh sectors")
    check(request(READ, SIZE - SECTOR, SECTOR, flags=FUA) == b"I" * SECTOR, "seed image")
    request(WRITE, 0, 3 * SECTOR, data=b"A" * (3 * SECTOR))
    request(FLUSH, flags=FUA)
    request(WRITE, 0, 2 * SECTOR, data=b"D" * (2 * SECTOR))
    request(WRITE, SECTOR, SECTOR, data=b"F" * SECTOR, flags=FUA)
    request(WRITE, SIZE - SECTOR, SECTOR, data=b"L" * SECTOR, flags=FUA)
    request(WRITE, 4096, MAX_IO, data=b"M" * MAX_IO)
    check(request(READ, 4096, MAX_IO) == b"M" * MAX_IO, "maximum transfer")

    request(READ, SIZE, SECTOR, error=EINVAL)
    request(READ, 0, MAX_IO + SECTOR, error=EOVERFLOW)
    request(READ, 0, 0, error=EINVAL)
    request(WRITE, 1, SECTOR, data=ZERO, error=EINVAL)
    request(WRITE, 0, 1, data=b"x", error=EINVAL)
    request(WRITE, 0, SECTOR, flags=2, data=ZERO, error=EINVAL)
    request(WRITE, SIZE - SECTOR, 2 * SECTOR, flags=FUA, data=ZERO * 2, error=ENOSPC)
    request(FLUSH, SECTOR, error=EINVAL)
    request(4, 0, SECTOR, error=EINVAL)  # TRIM is never advertised.
    visible = b"D" * SECTOR + b"F" * SECTOR + b"A" * SECTOR
    check(request(READ, 0, len(visible)) == visible, "overlapping sectors")
    check(request(READ, SIZE - SECTOR, SECTOR) == b"L" * SECTOR, "last sector")

    # Fence an admitted, incomplete FUA. Its body cannot reach this or any later attachment.
    client.peer.sendall(REQUEST.pack(REQUEST_MAGIC, FUA, WRITE, 1000, 0, SECTOR))
    check(endpoint._receiving.wait(WAIT), "missing pending request")
    endpoint.fence()
    check(client.peer.recv(1) == b"", "fenced socket still open")
    try:
        client.peer.sendall(b"X" * SECTOR)
    except (BrokenPipeError, ConnectionResetError):
        pass
    else:
        raise AssertionError("late write accepted")


def calibration():
    volume = Volume(initial_image=(b"I" * SECTOR).rjust(SIZE, b"\0"))
    with volume.attach() as endpoint, socket.socket(socket.AF_UNIX) as peer:
        client = Client(peer, endpoint.path)
        with unavailable():
            volume.cut()
        with unavailable(), volume.attach():
            pass
        with socket.socket(socket.AF_UNIX) as other:
            other.settimeout(WAIT)
            check(other.connect_ex(endpoint.path) != 0, "second connection accepted")
        exercise(endpoint, client)
    check(not os.path.exists(endpoint.path), "socket survived detach")
    with unavailable(), volume.attach():
        pass
    expected = b"A" * SECTOR + b"F" * SECTOR + b"A" * SECTOR
    for _ in range(2):
        volume.cut()
        with volume.attach() as endpoint, socket.socket(socket.AF_UNIX) as peer:
            request = Client(peer, endpoint.path).request
            check(request(READ, 0, len(expected)) == expected, "changed winner")
            check(request(READ, SIZE - SECTOR, SECTOR) == b"L" * SECTOR, "lost FUA")
            check(request(READ, 4096, MAX_IO) == bytes(MAX_IO), "surviving dirty sectors")
            request(DISC, flags=FUA)
            endpoint.fence()
        check(not os.path.exists(endpoint.path), "socket survived reconnect")
    rows = [row for row in volume.trace if row[1] in ("probe", "client")]
    check(all(len(row) == 7 for row in rows), "incomplete trace")
    check([row[2:] for row in rows if row[-1] == "fenced"] ==
          [[WRITE, FUA, 0, SECTOR, "fenced"]], "missing cancellation")
    check([row[1] for row in rows if row[2] == FLUSH and row[-1] == 0] ==
          ["probe", "client"], "unexpected flush")
    return volume.trace


def quarantine_control(reason):
    volume = Volume()
    try:
        with volume.attach() as endpoint, socket.socket(socket.AF_UNIX) as peer:
            client = Client(peer, endpoint.path)
            if reason == "oversized write":
                peer.sendall(REQUEST.pack(REQUEST_MAGIC, 0, WRITE, 1, 0, MAX_IO + SECTOR))
                check(peer.recv(1) == b"", "oversized payload admitted")
            elif reason == "incomplete NBD frame":
                peer.sendall(REQUEST.pack(REQUEST_MAGIC, FUA, WRITE, 1, 0, SECTOR) + ZERO[:-1])
                peer.shutdown(socket.SHUT_WR)
                check(peer.recv(1) == b"", "truncated write admitted")
            else:
                client.request(DISC)
            if reason != "missing explicit fence":
                endpoint.fence()
        if reason == "lost baseline":
            del volume._stable[BASELINE]
            volume.cut()
    except (AssertionError, EOFError) as error:
        if str(error) != reason:
            raise
    else:
        raise AssertionError("missing quarantine")
    check(not os.path.exists(endpoint.path), "socket survived quarantine")
    with unavailable():
        volume.cut()
    with unavailable(), volume.attach():
        pass


def negative_controls():
    for kind, size in ((bytes, 0), (bytes, SIZE - 1), (bytes, SIZE + 1), (bytearray, SIZE)):
        try:
            Volume(kind(size))
        except ValueError:
            continue
        raise AssertionError("invalid seed accepted")
    reasons = ["oversized write", "incomplete NBD frame", "missing explicit fence", "lost baseline"]
    for reason in reasons:
        quarantine_control(reason)
    return reasons


def main():
    if not hasattr(socket, "AF_UNIX") or os.name != "posix":
        raise SystemExit("Requires POSIX with Unix domain sockets.")
    trace = calibration()
    result = json.dumps({"trial": "E41", "failure_domain": "NBD backend RAM cache",
                         "guest_cut_tested": False, "storage_qualified": False,
                         "quarantined": negative_controls(), "trace": trace},
                        separators=(",", ":"))
    check(len(result) < 64 * 1024, "evidence limit")
    print(result)


if __name__ == "__main__":
    main()
