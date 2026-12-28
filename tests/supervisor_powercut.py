"""E40. Deterministic, in-memory rehearsal of the ADR-0044 cold recovery checks."""

from hashlib import sha256
import json
import struct


FRAME = struct.Struct(">8s16sQ8s")
SIZE = FRAME.size + sha256().digest_size
IDENTITY = b"private-fixture0"


def image(generation, operation, identity=IDENTITY):
    frame = FRAME.pack(b"AION-E40", identity, generation, operation)
    return frame + sha256(frame).digest()


OLD = image(1, b"previous")
NEW = image(2, b"reserved")
ALLOWED = {"aborted": (OLD,), "committed": (NEW,), "unknown": (OLD, NEW)}


class Quarantined(Exception):
    """A failed control or unproven head stops the trial."""


def require(condition, reason):
    if not condition:
        raise Quarantined(reason)


class Device:
    """Atomic byte records. Only the backing map and observer trace span cuts."""

    def __init__(self, backing, trace):
        self.backing = backing
        self.cache = {}
        self.trace = trace

    def read(self, key):
        return self.cache.get(key, self.backing.get(key))

    def write(self, key, value, *, fua=False):
        if fua:
            self.trace.append(f"fua {key}")
            self.cache.pop(key, None)
            self.backing[key] = value
        else:
            self.trace.append(f"write {key}")
            self.cache[key] = value

    def flush(self):
        self.trace.append("flush")
        self.backing.update(self.cache)
        self.cache.clear()

    def writeback(self, key):
        self.trace.append(f"writeback {key}")
        self.backing[key] = self.cache.pop(key)

    def cut(self):
        self.trace.append("cut")
        self.cache.clear()
        return Device(self.backing, self.trace)


def read_head(device):
    slot = device.read("head")
    require(slot in (b"a", b"b"), "missing or invalid head")
    data = device.read(slot.decode("ascii"))
    require(data is not None and len(data) == SIZE, "image size")
    frame = data[:FRAME.size]
    require(sha256(frame).digest() == data[FRAME.size:], "checksum")
    tag, identity, generation, _ = FRAME.unpack(frame)
    require(tag == b"AION-E40" and identity == IDENTITY, "foreign image")
    return data, generation


def publish(device, point):
    device.write("a", OLD)
    device.write("head", b"a")
    device.write("flushed", b"baseline")
    device.flush()
    _, generation = read_head(device)
    device.write("b", image(generation + 1, b"reserved"))
    device.flush()  # Stage data is stable before the directory entry changes.
    if point == "before-rename":
        return "aborted"
    device.write("head", b"b")
    if point == "before-reply":
        device.flush()
        return "committed"
    if point == "unknown-new":
        device.writeback("head")  # Independent of the missing directory barrier.
    elif point != "unknown-old":
        raise ValueError("unknown fault point")
    return "unknown"


def trial(point, fault=None):
    trace = []
    device = Device({}, trace)
    outcome = publish(device, point)
    winner = None
    generations = []
    for number in (1, 2):
        # No more flushes. The probes are outside the two image slots and directory.
        marker = bytes([number])
        device.write("volatile", marker)
        device.write("forced", marker, fua=True)
        require(device.read("volatile") == marker, "probe was never visible")
        device = device.cut()
        if fault and fault[0] == number:
            _, key, replacement = fault
            device.backing[key] = replacement
        require(device.read("volatile") is None, "volatile write survived")
        require(device.read("flushed") == b"baseline", "lost flush")
        require(device.read("forced") == marker, "lost FUA")
        data, generation = read_head(device)
        require(data in ALLOWED[outcome], "unexpected image")
        require(winner is None or data == winner, "winner changed")
        winner = data
        generations.append(generation)
    return {"case": point, "publication": outcome, "generations": generations, "trace": trace}


def negative_controls():
    damaged = OLD[:-1] + bytes([OLD[-1] ^ 1])
    cases = [
        ("cache-retained", "unknown-old", 1, "volatile", b"\x01", "volatile write survived"),
        ("flush-dropped", "unknown-old", 1, "flushed", None, "lost flush"),
        ("fua-stale", "unknown-old", 2, "forced", b"\x01", "lost FUA"),
        ("no-head", "unknown-old", 1, "head", None, "missing or invalid head"),
        ("truncated", "unknown-old", 1, "a", OLD[:-1], "image size"),
        ("trailing", "unknown-old", 1, "a", OLD + b"x", "image size"),
        ("corrupt", "unknown-old", 1, "a", damaged, "checksum"),
        ("mixed", "unknown-old", 1, "a", OLD[:32] + NEW[32:], "checksum"),
        ("foreign", "unknown-old", 1, "a", image(1, b"previous", b"other"), "foreign image"),
        ("rollback", "unknown-old", 1, "a", image(0, b"earlier"), "unexpected image"),
        ("skipped", "unknown-old", 1, "a", image(3, b"skipped"), "unexpected image"),
        ("divergent", "unknown-new", 1, "b", image(2, b"rival"), "unexpected image"),
        ("stage-promoted", "before-rename", 1, "head", b"b", "unexpected image"),
        ("commit-lost", "before-reply", 1, "head", b"a", "unexpected image"),
        ("late-publication", "unknown-old", 2, "head", b"b", "winner changed"),
        ("late-rollback", "unknown-new", 2, "head", b"a", "winner changed"),
    ]
    rejected = {}
    for name, point, number, key, value, reason in cases:
        try:
            trial(point, (number, key, value))
        except Quarantined as error:
            if str(error) != reason:
                raise
            rejected[name] = reason
        else:
            raise AssertionError(f"accepted {name}")
    return rejected


def main():
    results = []
    for point, expected in [("before-reply", 2), ("before-rename", 1),
                            ("unknown-old", 1), ("unknown-new", 2)]:
        result = trial(point)
        require(result["generations"] == [expected, expected], "wrong schedule")
        results.append(result)
    print(json.dumps({"trial": "E40", "failure_domain": "in-memory write-back model",
                      "guest_cut_tested": False, "storage_qualified": False,
                      "results": results, "quarantined": negative_controls()}))


if __name__ == "__main__":
    main()
