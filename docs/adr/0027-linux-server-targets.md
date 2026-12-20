# ADR 0027 — Native Linux server targets

Experimental M4 decision, E17. Applies to server and cart-server, including the cart worker.

| Manifest target | Cargo target | ELF machine | OCI platform |
|---|---|---:|---|
| linux-x86_64 (default) | x86_64-unknown-linux-gnu | 62 | linux/amd64 |
| linux-arm64 | aarch64-unknown-linux-gnu | 183 | linux/arm64 |

Each server declares one target. Its libraries must include that target. Changing the manifest requires regenerating aion.lock. Check, lock, SBOM and offline audit can run on other hosts. CLI release targets remain unchanged.

On a trusted, isolated ARM64 Linux GNU host with the [server prerequisites](../../README.md) and [static packaging tools](0016-server-sbom.md#e16-local-image), run as a non-root user with the configured loopback port available.

```sh
aion new shop --template cart-server --target linux-arm64
aion lock shop
aion check shop --locked
aion audit shop --json
aion test shop --target linux-arm64 --json
aion build shop --profile dev --target linux-arm64 --json
aion package oci shop --product server --arch arm64 --json
```

A request conflicting with the manifest fails with E-TARGET-001. Execution requires a CLI compiled for the matching GNU platform (E-HOST-001). Cargo receives the explicit triple. The CLI checks the ELF64 little-endian header and machine before testing or exporting the executable. Packaging also checks static linkage. Each archive targets one architecture.

CI checks the host machine, runs HTTP and worker tests, compares two archives on the same host, verifies the extracted ELF and tests the image in Docker. Each Ubuntu job retains the cart lock, build report and SBOM separately. Cross-compilation, emulation and certification remain open.

## E18 local multi-platform index

`aion package oci-index --amd64 FILE --arm64 FILE --output DIRECTORY [--json]` assembles the single-platform AION archives as an [OCI image layout](https://github.com/opencontainers/image-spec/blob/v1.1.1/image-layout.md). Each archive must be a regular USTAR file of at most 64 MiB. The output directory must be new, with an existing parent in the operator's workspace.

The CLI checks each archive's platform, manifest, config and uncompressed layer. It checks the referenced size and SHA-256 for every blob, the config's layer digest and the server's ELF machine. The output uses the original content bytes, stores each referenced blob by digest and emits a deterministic [OCI index](https://github.com/opencontainers/image-spec/blob/v1.1.1/image-index.md) with `linux/amd64` followed by `linux/arm64`. Each top-level descriptor points directly to a platform manifest. The layout is untagged and unsigned. The input archives retain their individual Docker-compatible manifests and tags.

`--json` returns `schema_version` 1.0, the requested `layout` path, `index_sha256` for the exact index bytes and the two `manifests` descriptors. E-OCI-002 identifies malformed or inconsistent image inputs and E-OCI-003 an existing output. The layout is staged beside the destination and becomes visible after assembly succeeds.

CI assembles the index twice from the archives already tested on the native amd64 and arm64 runners. It checks both descriptor chains against their input bytes, verifies reproducibility and keeps the combined layout as a workflow artifact for 14 days.
