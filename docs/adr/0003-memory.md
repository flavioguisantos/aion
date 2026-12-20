# ADR-0003 — Memory

Status — Accepted for M3 static checking and experimental single-module Rust emission

## Direction

Use affine ownership for opaque Resource values. A move invalidates the previous binding. Unused owners are legal. Restrict loans to calls so the checker needs no inferred lifetimes or heap tracking. Shared readers coexist and an exclusive writer excludes every other access. See the [rules](../language/spec.md) and [tests](../../crates/aion-syntax/tests/m3.rs).

The [resource emitter](../../crates/aion-ir/src/resource.rs) checks the module before translating it directly to safe Rust. It preserves the distinction between a value, a shared reference and an exclusive reference. The Rust host wraps its payload in a non-Copy Resource and supplies it to an exported function. AION can move, borrow or return it without inspecting the payload. A returned owner passes to the caller. A loan does not release the owner.

Assignment evaluates its right side before releasing the previous live value. Reinitializing a moved slot releases nothing. On normal exit, branch return, domain rejection or checked overflow, remaining locals drop in reverse declaration order, then remaining parameters in reverse parameter order. Previously evaluated owned temporaries also drop if argument evaluation stops. Rust drop flags track which bindings remain live. A moved binding does not release its former value.

Host destructors must be synchronous, infallible and non-panicking. Fallible flush or close operations require an explicit future API. There is no guarantee after process abort, forced termination or a host that deliberately leaks its returned value. This experiment has no external effects, arbitrary pointers, FFI contract or package linking. The scalar release backend remains separate.

## Alternatives and verification

Reference counting or tracing could simplify some APIs but change resource lifetime and runtime costs. The [AION cases](../../tests/resources/cleanup.aion) and [Rust host](../../tests/resources/host.rs) exercise transfers, reborrows, both branch returns, replacement, reinitialization, partial calls, rejection and overflow. Each payload records destruction in a shared trace. Linux additionally checks that a real file descriptor disappears after rejection. The [isolated harness](../../tests/resource_cleanup.py) compiles and runs the host at optimization levels 0 and 2 on Linux and WASI. The default CI type-checks the generated Rust without executing it.
