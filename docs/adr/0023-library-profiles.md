# ADR-0023 — Library profiles and adapters

Status — Implemented for the local scalar experiment

## Decision

The optional project.profile field defaults to std for compatibility. The order is core, alloc, std. An edge may point to the same or a lower profile. Check every edge, including transitive dependencies. Only std may declare external effects. These rules constrain declarations. Allocator APIs, resource execution and permission enforcement are pending.

CLI and lib products can declare linux-x86_64, wasm32-wasip1 or both. A probe requires a std CLI root, a matching target and the exact local lock. The public main receives i32 arguments and returns i32. The linker expands checked calls in argument order, binds parameters in a fresh scope and preserves early rejection. It limits expansion to 256 calls, eight active functions, 32 active expression levels and 256 instructions. Unsupported operations fail before output.

The domain uses checked arithmetic and ordered rejection guards. The process adapter owns argument parsing and text output. Rust's standard library supplies platform-specific process I/O. Generated target guards reject the wrong architecture or OS and require preview 1 on WASI. Rust emission uses numeric registers and escaped rejection labels. No project scripts, compiler plugins or system compiler calls run inside the CLI.

## Alternatives and evidence

Separate domain implementations would duplicate validation rules. A general linker would require a stable ABI, layout and runtime policy. Bounded expansion keeps the [experiment](../../examples/shared-cart/README.md) small but excludes general recursion and can expand repeated calls. Profile validation alone does not prove a standalone no-std binary. Both adapters use a std host.
