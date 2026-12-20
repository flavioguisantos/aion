# AION

Experimental syntax checker and CLI project generator. The included Rust workspace runs without an AI service. The language design is open. There is no AION runtime, code generation, type checker, package resolver or certified deployment target.

## Try it

Use Rust 1.90.0 with Cargo, rustfmt, Clippy and a native linker in an authorized isolated workspace. From the repository root choose an unused project name.

```sh
cargo build --workspace --locked
cargo run --locked -p aion-cli -- new hello --template cli
cargo run --locked -p aion-cli -- check hello/src/main.aion --json
```

A successful check returns an empty `diagnostics` list with `schema_version` 1.0 and `scope` set to `syntax`. Check `tests/compile-fail/semicolon.aion` to see a missing semicolon reported at line 4, column 5. The checker never runs AION code.

The locally built Windows executable can also be invoked with `.\target\debug\aion.exe --help`. Build artifacts and local tools are ignored by Git.

[Grammar and CLI](docs/language/spec.md) · [Architecture](docs/architecture/README.md) · [Verification](CONTRIBUTING.md) · [Compatibility](docs/targets/compatibility.md) · [Project plan](AION/README.md)

License selection is pending maintainer approval.
