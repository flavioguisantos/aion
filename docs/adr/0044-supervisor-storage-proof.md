# ADR-0044 — Isolated proof of supervisor storage and writer fencing

Status — Proposed test protocol (E38) with a [writer-process trial](#writer-process-trial-e39) (E39), an [in-memory rehearsal](#volatile-state-rehearsal-e40) (E40), a [block backend calibration](#block-backend-calibration-e41) and a [two-case ext4 guest trial](#disposable-ext4-guest-trial-e41) (E41). Storage qualification remains pending. M5 remains partial.

## Candidate and limits

Test [ADR-0043](0043-workflow-reservation.md) in a disposable offline Linux x86_64 guest with one dedicated, exclusively attached 64 MiB data volume. Pin the kernel, [ext4](https://docs.kernel.org/admin-guide/ext4.html) with internal journal, ordered data and barriers, virtual device, cache policy and backing store. Exclude shared folders, overlays, network filesystems and workspace data. A whole snapshot fits the logical limit and gives one publication point across workflows.

Use synthetic inputs and guard facts from the [E37 model](../../crates/aion-cli/src/workflow/reservation.rs). Confine faults to authorized disposable resources. E38 provisions nothing. Only fixture processes exercise storage. No worker runs, no host is enabled and no manual format, CLI or MCP behavior changes.

Initialize a fresh private directory and supervisor identity once. Persist the initial files and directory entries through their parents before testing. Only `head` holds authority. Encode the complete `supervisor-v1` generation, including sessions, counters, both slot levels, grants, spent requests, histories and audits. Specify a canonical, versioned encoding with lengths and an integrity check. Bound reads and allocations before decoding. Reject unknown, duplicate, trailing, malformed or inconsistent data.

Measure encoded bytes, including framing and indexes. Enforce 2 MiB per snapshot, 16 lifetime workflows, 64 KiB and 256 events per workflow, one outstanding grant and three analyst attempts per workflow. Each fixed audit must fit the approved limit up to 4 KiB. Replace E37 size estimates with measured worst cases. Reserve all remaining control, outcome, review, cancellation and recovery paths across workflows before each write. Check counters, blocks, inodes, metadata and journal space. Allow one additional 2 MiB staging file and no recovery copies. Refuse if headroom cannot be guaranteed.

## Writer protocol

Trust the fixture, kernel and exclusive custody of the volume and directory. Bind each open to the provisioned volume, private directory and permanent lock file. Pin directory handles, check ownership, permissions and file identity before and after locking, and reject links, aliases, mount changes or replacement. Never recreate a missing lock or lock the replaceable snapshot. Linux [flock](https://man7.org/linux/man-pages/man2/flock.2.html) is advisory and follows the open file description. Require separate opens, exclusive nonblocking acquisition and no duplicated, inherited or transferred handles.

1. Serialize every mutation and recovery. Reject contention immediately. Open `head` afresh under lock, replay all workflows from revision zero and compare reconstructed state, grant consumption, audits, counters and both slots. Check scope, expected generation, session, revision, run, consent and capacity as applicable. Discard pre-lock reads. Hold the lock across reservation, preparation and simulated release. Unlock during simulated execution.
2. For each transaction validate the complete successor at generation +1. Exclusively create `stage` in the same directory, write all bytes, [fsync](https://man7.org/linux/man-pages/man2/fsync.2.html) the file, check close, [rename](https://man7.org/linux/man-pages/man2/rename.2.html) it over `head`, then fsync the directory. Check every result. Acknowledge only after the final barrier. Leave no deferred publication or open snapshot handle at unlock.
3. On uncertainty revoke the owner's simulated release and completion rights. The test controller must prevent any further writes across restarts until recovery succeeds. Emergency stop stays independent of disk and lock. Before takeover require positive evidence of predecessor exit or irreversible guest destruction, no surviving handles, queued operations or alternate attachment capable of later publication, and fresh lock acquisition. Never break a lock, expire an owner by timeout or infer death from a PID. Require a fresh committed session before issuing new grants.

## Outcomes and recovery

| Observation | Required decision |
| --- | --- |
| Refusal or proven abort | A fenced process exit before submitting rename can prove abort if the old head is intact and no write can publish later. Retain exactly the old state. Test short writes, interruption and full storage before rename. Refuse further writes until capacity and safe staging cleanup are proven. |
| Committed | Successful file and directory barriers around replacement require exactly the new generation even if the reply is lost. A caller missing the reply treats the result as unknown until recovery proves it. |
| Unknown | An interrupted rename, incomplete directory barrier, lost owner during publication or ambiguous return freezes progress. Treat I/O errors and lost storage guarantees as quarantine even if a later sync succeeds. Never retry the transaction, refund consent or promote staging data. |

A process restart can expose cached state after rename and before directory sync. Neither rereading nor syncing that view proves prior durability. After fencing an unknown publication, keep the trial quarantined until independently observed volatile-state loss, normal [journal recovery](https://docs.kernel.org/filesystems/ext4/journal.html) on the same continuously controlled volume and fresh locked replay establish the durable head.

For each cold trial compare the recovered bytes with the expected predecessor for a proven abort, the exact successor for a completed barrier with lost acknowledgment, or either complete image for an unresolved publication. Before any new transaction repeat the abrupt cut and recovery. Require the identical winner twice, with no delayed publication. Only then remove any verified orphan `stage` under lock and sync the directory before reuse.

Assume truthful flushes, no rollback, restore, cloning or concurrent attachment. A valid older snapshot can pass every in-store check. Reject loss of custody, missing or foreign authority, regression, skipped generation, divergent bytes or any unproven head supervisor-wide. Never reset, repair from logs or choose the largest generation. An independent controller outside the failure domain records expected generations, fingerprints and observed barriers for comparison only. It cannot supply a recovery decision or rebuild state. Without demonstrable continuity the candidate is unsupported.

## Required observations

Start with a successful commit and a proven abort. Place deterministic barriers before and after acquisition, replay, creation, partial and complete writes, each sync, close, rename, acknowledgment, unlock and recovery. Interrupt every transaction class, including session rotation, grant replacement, controls and reconciliation. Repeat with lost replies and injected `EINTR`, `ENOSPC` and `EIO` where applicable. Demonstrate both outcomes of an unknown publication against independent byte-for-byte expectations.

| Trial | Evidence required |
| --- | --- |
| Competing processes | Suspend a lock holder through a competing start. Observe prompt refusal and unchanged loser. Resume a delayed reader after another commit and reject its stale request. Fence a dead writer, commit a successor and verify it survives delayed messages and restart. Reject a substituted lock and leaked handles. |
| Reservation and recovery | Race duplicate and distinct workflows. Observe one spent grant, one start, one attempt and both slots together or none. Reject old-session grants. Reconcile a stranded reservation without release. Prepared runs keep both slots pending until matching synthetic cleanup proof. Never recreate the launcher. |
| Controls and outcomes | Race pause, cancel and completion. A lost stop write never restores success rights. Preserve only committed clean review eligibility. Reconcile failed active attempts once, pair interrupted resume with failure, preserve terminal cancellation and require fresh consent for explicit retry. |
| Bounds and damage | Exercise exact limits, one byte or event short, exhausted counters and repeated crashes with stale staging. Complete reserved paths at the boundary. Reject truncated, mixed, corrupt and foreign heads. Break custody with a valid rollback and verify quarantine. |

Report process death with a surviving kernel separately from an abrupt guest cut without shutdown. For storage-loss evidence also discard unflushed state throughout the modeled device stack. Trace [flush and force-unit-access behavior](https://docs.kernel.org/block/writeback_cache_control.html) and show a volatile control write disappears while a previously flushed control survives. A guest reset with surviving host caches proves only guest failure. Limit claims to the tested failure domain. Physical power-loss tolerance remains unproven without separate hardware evidence.

Proposed harness ceilings per trial are 120 seconds, 30 further seconds for teardown and 64 KiB of evidence. Before starting require enforceable limits on case count, CPU, RAM and total storage. Retain a redacted matrix of build, configuration, fault point, failure domain, barrier results, generations, replay verdict, resource peaks and cleanup. Exclude payloads, secrets, grant material and paths per [ADR-0042](0042-workflow-execution.md). Stop on mismatch, timeout or missing evidence. Verify fixture processes, handles and attachments are gone and dispose only of identified test resources. Quarantine uncertain leftovers. Require every observation and clean teardown before accepting this configuration. Containment and execution still require separate proofs.

## Writer process trial (E39)

Run the [standalone test](../../tests/supervisor_storage.py) from the repository root as an unprivileged user in an isolated Linux x86_64 environment with Python 3.11+, procfs and local ext4 on `/tmp`. It uses the standard library, needs no network and creates a private directory per case. It accepts no storage path and never opens a real workflow.

```sh
python3 -I -B -S tests/supervisor_storage.py
```

Each 72-byte image contains the eight-byte `AION-E39` tag, a random 16-byte fixture identity, an unsigned big-endian 64-bit generation, an eight-byte operation label and a SHA-256 checksum. The controller compares exact images. Distinct labels distinguish the abandoned writer and its successor even at the same generation. Each spawned process opens its own lock and checks the mount, device, inode, ownership, mode and link count. Pipes hold processes at named barriers. A kill must be confirmed by joining that child and observing its `SIGKILL` exit status before a new process takes the lock.

| JSON case | Required observation with the same kernel |
| --- | --- |
| `competition` | While the owner waits before rename, a contender returns `busy` and exits with both files unchanged. The owner commits. A reader that saw generation 0 before locking must reject its stale write. A fresh process verifies generation 1. |
| `before-rename` | Kill after file sync and close. A new process verifies generation 0 and the exact orphan under lock, removes the orphan and syncs the directory. A different generation 1 commit survives a delayed stale request and a fresh read. |
| `before-directory-sync` | Kill after rename. A fresh process sees generation 1. The controller classifies publication as unknown and refuses further writes. Visibility gives no cold recovery evidence. |
| `before-reply` | Kill after the controller observes successful directory sync. A fresh process must see the exact committed successor. The caller missed the reply and remains blocked in this trial. |
| `replacement` | Replace the lock while retaining the original inode. The writer rejects the substitute without staging or changing generation 0. |

Success emits one JSON object after all five cases and cleanup. A mismatch or timeout fails the run. Each case has a 90-second alarm, 10-second response and join limits and a 20-second disposal alarm. The test limits each process to 30 CPU seconds, 256 MiB of address space and 64 KiB per regular file. Disposal checks for surviving children, verifies the private directory and validates its inventory before unlinking files. Unverified setup or teardown can leave quarantined resources. Never reuse those directories.

These tests cover cooperating fixture processes under exclusive directory custody. Quarantine is held by the surviving controller until disposal. The trial uses a miniature image and skips workflow replay, encoded capacity checks, deliberate handle leaks and storage fault injection. It provisions no dedicated volume, enforces no aggregate volume quota and performs no guest reset or loss of volatile state. The full protocol above, including cold recovery, remains open. The CLI, MCP and execution boundary are unchanged.

## Volatile state rehearsal (E40)

Run the [standalone model](../../tests/supervisor_powercut.py) offline with standard-library Python. It accepts no paths, creates no files or processes and emits one deterministic JSON object. A mismatch exits with an error.

```sh
python3 -I -B -S tests/supervisor_powercut.py
```

The model uses atomic byte records in two private maps. Ordinary writes enter a volatile cache. A flush persists the cache, FUA persists only its own record and a scheduled writeback can persist one dirty record independently. A cut discards the cache and reopens the same backing map. Only the `head` selector names the authoritative image. Both image slots use the 72-byte E39 layout with tag `AION-E40` and a fixed synthetic identity. The second slot is flushed before publication.

| Schedule | Observed publication | Required generation after both cuts |
| --- | --- | --- |
| `before-reply` | Directory barrier completed, reply lost | 2 |
| `before-rename` | Aborted with a stable staged image | 1 |
| `unknown-old` | Replacement cached when cut | 1 |
| `unknown-new` | Replacement written back before the directory barrier | 2 |

Before each cut, write a volatile marker and a separate FUA marker for that round. Verify that the volatile marker is visible. After each cut require its absence, the original flushed baseline and the current FUA marker. No flush or publication intervenes between cuts. For either unknown schedule the verifier allows both exact images on first recovery. The second observation must match the first byte for byte. The harness separately checks which schedule ran.

Sixteen negative controls inject damage into the surviving map. Each must trigger its expected quarantine reason. They cover failed probes, missing authority, invalid framing or checksum, foreign and divergent images, skipped or regressed generations, stage promotion, loss of a committed image and a changed winner in either direction.

This rehearses the checks and evidence format only. There is no real device, guest, filesystem, lock, journal, hardware cache or workflow replay. Record atomicity and exclusive custody are model assumptions. The trace records simulated operations. Passing this test supplies no ext4 or power-loss evidence.

## Block backend calibration (E41)

Run the [standalone calibration](../../tests/supervisor_nbd.py) with standard-library Python 3.11+ on Linux. It uses a private Unix domain socket under `/tmp`. It accepts no storage path, opens no device and uses no TCP, kernel NBD driver or hypervisor.

```sh
python3 -I -B -S tests/supervisor_nbd.py
```

The backend implements a subset of [fixed newstyle NBD](https://github.com/NetworkBlockDevice/nbd/blob/master/doc/proto.md). It accepts one client per socket and requires `NBD_OPT_GO` with block size negotiation for the unnamed 64 MiB export. Reads and writes must align to 512 bytes and transfer at most 1 MiB. Requests execute serially with simple replies. Ordinary writes replace dirty sectors. Flush moves all dirty sectors to stable RAM. FUA writes update only their own stable sectors and discard overlapping dirty copies. Both maps live in one controller process. Losing that process ends the trial.

For integration, initialize `Volume()` once or pass exactly 64 MiB of disposable fixture bytes as `initial_image`. In `with volume.attach() as endpoint`, give the client only `endpoint.path`. Pause the client and call `endpoint.fence()` inside the context. The fence serializes with applied requests and replies, shuts down the socket and joins the serving thread. A request still awaiting data cannot publish after the fence. A client that already sent `NBD_CMD_DISC` also requires an explicit fence. Neither detach nor fence flushes the cache. Unexpected EOF, missing completion evidence, failed probes and incomplete teardown prevent reuse.

After leaving the context, call `volume.cut()` before reconnecting. This tests three private sectors immediately beyond the export through the same cache. A baseline flushed during construction must survive both cuts. Each round writes a volatile marker, writes a different sector with FUA, confirms visibility and drops the entire dirty map. The volatile sector must read as zero and the forced sector must hold that round's marker. Reattach to the same `Volume` through a fresh socket. At most two cuts are allowed.

The calibration checks overlapping writes, the last sector, maximum transfer, refused options and commands, invalid flags, alignment and bounds. It fences a pending FUA before sending its payload and rejects the late send. Both reconnects must return the same exact flushed and forced bytes with no dirty overwrite. Invalid seed images must fail at construction. Four separate volumes must enter quarantine on an oversized write header, truncated FUA payload, missing explicit fence or lost baseline. The oversized write fails before payload allocation.

Success emits one JSON object under 64 KiB. Each I/O row in `trace` contains the sequence number, source, NBD command, flags, byte offset, length and outcome. Numeric outcomes are reply status codes, `closed` marks disconnect and `fenced` marks cancellation before application. Completion records a successful reply send, without proving client receipt. Cut rows include the round and discarded sector count. The backend caps the trace at 768 events, negotiation at 16 options of at most 4 KiB each, socket waits at ten seconds and frame reception at a 120-second connection deadline.

The standalone run tests loss of this backend's dirty RAM through a live NBD connection. It supplies no guest, journal, supervisor replay or physical durability evidence. A guest controller must also enforce the full trial limits, verify guest destruction independently and account for every cache above the backend.

### Future disposable guest adapter

1. Pin an offline x86_64 virtual machine runner, bootable Linux kernel and minimal root image with the fixture and ext4 tools. Require a private control channel, external resource limits, exclusive ownership of the disposable data volume and an instrumented block backend with separate stable and volatile storage. Keep the observer and redacted event trace outside the guest and volatile cache.
2. Calibrate the backend first. Reserve private probe addresses outside the guest-visible filesystem in the same cache and failure domain. Trace ordered request IDs, write flags, flushes, FUA and completions. Flush the baseline before publication. Verify that a probe FUA leaves a preceding ordinary probe volatile in this profile. Reject any hidden cache, unobserved flush, missing completion evidence or failed probe.
3. At the selected writer barrier, stop guest execution and close admission to guest I/O. Record which requests completed and fence pending requests against future publication. Issue the two round probes through the backend. Abruptly discard guest state and all unflushed device state without a shutdown, detach flush or snapshot restore. Preserve the stable backing and trace. Prove the old owner and all paths for delayed writes are gone.
4. Check the probes and boot a fresh guest with exclusive access to the same backing. Allow normal journal recovery and read the head under a fresh lock. Record exact comparison results outside the guest. Repeat the cut and recovery before any fixture mutation or orphan removal. Keep uncertain resources quarantined. Apply the full limits, matrix and teardown requirements above before claiming qualification.

## Disposable ext4 guest trial (E41)

The [optional controller](../../tests/supervisor_guest.py) compiles a [static init fixture](../../tests/supervisor_guest.c), makes a private 64 MiB ext4 image with `mkfs.ext4`, and seeds a fresh in-memory NBD volume per case. Run on unprivileged isolated Linux x86_64 with Python 3.11+, a C compiler with static libc, e2fsprogs and trusted, versioned QEMU and kernel artifacts. The kernel needs initramfs, serial console, devtmpfs, VirtIO PCI and block support, and ext4 built in. The four input paths refer to the QEMU executable, kernel, BIOS and QEMU firmware directory.

```sh
python3 -I -B -S tests/supervisor_guest.py \
  --qemu "$QEMU" --kernel "$KERNEL" --bios "$BIOS" --firmware "$FIRMWARE_DIR"
```

The guest runs with one TCG CPU, 384 MiB RAM, a private serial pipe and a single VirtIO disk over [QEMU's Unix NBD transport](https://www.qemu.org/docs/master/system/invocation.html). The controller waits for a named serial barrier, stops the guest, fences the NBD endpoint, kills and reaps that guest, then discards dirty sectors using the calibrated backend. The next guest opens a fresh connection to the preserved stable RAM and mounts ext4 normally. It compares the authoritative bytes while holding the fixture lock. The second cut happens after the first verification and before any further fixture update.

| Case | Writer barrier | Expected after each of two cuts |
| --- | --- | --- |
| Abort | Stage file synced and closed before rename | Exact predecessor |
| Commit | Stage file synced and closed, rename and directory sync completed | Exact successor |

The report includes acknowledged writer flushes, discarded sector counts and whether the kernel reported journal recovery on each reboot. Each serial wait is bounded at 15 seconds and checks at most 64 KiB. This configuration tests actual ext4 guest death and loss of an instrumented cache while the controller survives. The stable backing is process RAM. Full replay, an unknown publication with both possible outcomes, the rest of the fault matrix, resource qualification and physical power-loss tolerance remain pending.
