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

CI checks the host machine, runs HTTP and worker tests, compares two archives on the same host, verifies the extracted ELF and tests the image in Docker. Each Ubuntu job retains the cart lock, build report and SBOM separately. These checks cover the tested environments only. Cross-compilation, emulation, multi-platform indexes and certification remain open.
