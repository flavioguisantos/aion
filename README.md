# AION

Experimental static checker and CLI project generator. AION checks local packages, names, function calls, i32 and bool types, mutable variables and terminal branches without an AI service. A separate [portability experiment](examples/shared-cart/README.md) compiles a small pure subset via Rust for Linux and WASI. General-purpose build, run, registry access and target certification are pending.

The experimental [M3 checker](docs/language/spec.md) tracks resource moves, call-scoped borrows and declared effects. Compare [a valid transfer](tests/compile-pass/transfer.aion) with [use after move](tests/compile-fail/moved.aion). The separate [resource probe](docs/adr/0003-memory.md) emits a Rust module with deterministic cleanup for host-supplied values. To inspect it, run `aion probe tests/resources/cleanup.aion emit-resource`.

## Try it

Use Rust 1.90.0 with Cargo, rustfmt, Clippy and a native linker in an authorized isolated workspace. From the repository root choose an unused project name.

```sh
cargo build --workspace --locked
cargo run --locked -p aion-cli -- new my-app --template cli
cargo run --locked -p aion-cli -- check my-app/src/main.aion --json
cargo run --locked -p aion-cli -- check tests/compile-pass/cart.aion --json
cargo run --locked -p aion-cli -- check tests/projects/cart --locked --json
cargo run --locked -p aion-cli -- test examples/shared-cart --target linux-x86_64 --json
cargo run --locked -p aion-cli -- probe examples/shared-cart --target wasm32-wasip1 eval 3 125
```

The final command evaluates the [linked cart](examples/shared-cart/README.md) with the reference interpreter and prints `375`. The isolated Linux test suite separately compiles and runs both target adapters.

The experimental [release gate](docs/adr/0021-release-gate.md) runs generated programs. Use it only with reviewed projects in an isolated Linux x86_64 environment. It creates unsigned local candidates for Linux and WASI. Distribution remains disabled.

The [cart project](tests/projects/cart/aion.toml) imports a public function from [pricing](tests/projects/cart/packages/pricing/src/lib.aion). After reviewing intentional changes, run `aion lock tests/projects/cart` to refresh the [local lockfile](docs/adr/0007-package-integrity.md). Commit it alongside the manifests and sources.

A successful check returns an empty `diagnostics` list with `schema_version` 1.1 and `scope` set to `semantic`. Check `tests/compile-fail/duplicate.aion` to see a duplicate at line 4 and its first declaration at line 3. Clients using the original grammar and JSON 1.0 should add `--syntax-only`. The checker never runs AION code.

The locally built Windows executable can also be invoked with `.\target\debug\aion.exe --help`. Build artifacts and local tools are ignored by Git.

[Grammar and CLI](docs/language/spec.md) · [Architecture](docs/architecture/README.md) · [Verification](CONTRIBUTING.md) · [Compatibility](docs/targets/compatibility.md) · [Project plan](AION/README.md)

License selection is pending maintainer approval.
