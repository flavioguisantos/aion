# ADR-0030 — Local cart worker

Status — E11 experimental, Linux x86_64 GNU development

## Delivery contract

The [cart-server template](../../examples/shared-cart/server/aion.toml) declares `worker_store = "receipts"` under capabilities.server. Omitting this permission disables worker mode. The executable starts HTTP with no arguments. With `--worker ID` it handles one delivery from stdin through EOF, without binding a socket. Only the host adapter accesses files. AION computes the same pure quote as [HTTP](0024-cart-contract.md).

Use a stable, case-sensitive ID of 1–64 ASCII letters, digits, underscores or hyphens. Supply one UTF-8 cart object of up to 16384 bytes. The key belongs to the entire store. Field order, whitespace and equivalent JSON escapes are insignificant. Item order, references and optional totals are significant. Use synthetic data and opaque IDs since command line arguments can be visible to other processes.

| Exit | JSON on stdout | Caller action |
|---|---|---|
| 0 | event committed or replayed, id and result | Acknowledge the delivery |
| 2 | error invalid_id, body_too_large, invalid_cart, total_mismatch, domain error, overflow or id_conflict | Correct the input or quarantine the job |
| 1 or interruption | storage_or_io, startup diagnostic on stderr or missing output | Check the host and retry the same ID and body with bounded backoff |

Example success is `{"event":"committed","id":"job-1","result":{"total_cents":375}}`. Only successful quotes reserve IDs. An existing receipt takes precedence over later catalog changes. The HTTP endpoint remains stateless.

## Commit and recovery

Run as a non-root user in a trusted working directory with a dedicated, existing receipts directory owned by that user, mode 0700. Use a local case-sensitive filesystem supporting advisory locks, hard links and directory sync. Every cooperating worker locks the directory exclusively before lookup. This serializes all IDs. A new result is written to a private temporary file, synced, linked to ID.json without replacement, then the temporary name is removed. Sync the directory before acknowledging either a commit or a replay.

A stopped process releases its lock. SIGTERM interrupts this one-shot worker. If no receipt exists on retry, pure calculation can run again. If the response was lost after publication, replay returns the stored result. Interrupted writes can leave hidden .pending-* files, ignored by lookup. Inspect them offline with all workers stopped. Retain receipts through the entire redelivery window. Deletion resets deduplication.

The receipt is the sole durable effect. It contains the full normalized request in plaintext. Protect the store and its parent from other writers. Structural checks cannot detect all edits to a valid receipt. No broker, automatic cleanup, distributed locking, external payment guarantees or power-loss certification. The caller supplies deadlines and retry policy.

[Linux integration tests](../../tests/server_http.py) exercise concurrent deliveries, interrupted execution, lost acknowledgement, invalid inputs, conflicting IDs, invalid storage and replay after recompilation.
