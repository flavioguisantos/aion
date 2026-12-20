# ADR-0007 — Package integrity

Status — Accepted for local static checks only

## Direction

Resolve the [manifest subset](../../schemas/project-manifest.schema.json) offline. Each project has one product. CLI uses src/main.aion and libraries use src/lib.aion. Both declare one or both of linux-x86_64 and wasm32-wasip1. Each dependency must cover every target declared by its consumer. See [profiles and adapters](0023-library-profiles.md). These declarations do not certify execution.

Use the following declaration in the [root manifest](../../tests/projects/cart/aion.toml) or a library manifest.

```toml
[dependencies]
pricing = { path = "packages/pricing", version = "0.1.0" }
```

All paths start at the selected workspace root, including transitive dependencies. The path must be exactly packages/KEY. Each key must be a package name without hyphens and match its library name. Use edition v0 and version 0.1.0. The module name matches the package name with hyphens replaced by underscores. No aliases, remote sources, scripts or version selection. Check all declared edges, including unused ones, before accepting the graph. Reject cycles. Limit the graph to 64 packages, 64 KiB per manifest, 1 MiB per source and 8 MiB total source.

The Rust reader checks the exact supported shape and semantic constraints. CI also validates TOML fixtures against the JSON Schema. The CLI reads UTF-8, normalizes CRLF to LF and compares the entire canonical JSON lock, including the final newline. Format 1 records the root, sorted package names, versions, relative paths, dependencies, targets and SHA-256 of each manifest and entry. Comments therefore matter. Check never updates it. Explicit lock writes a new sibling file and renames it after validation. Review changes in version control. Anyone with write access to both inputs and lock can replace both.

## Alternatives and verification

A remote registry adds trust and availability concerns. Cargo.lock covers Rust only. [CLI tests](../../crates/aion-cli/tests/cli.rs) regenerate the same committed lock in fresh directories with both line endings. A root release-tests.json adds tests_sha256 to the lock. The [candidate gate](0021-release-gate.md) requires this file.
