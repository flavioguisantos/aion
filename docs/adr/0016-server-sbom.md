# ADR-0016 — Server dependency SBOM and local OCI packaging

Status — E15 and E16 experimental subset of the OCI and supply chain plan

## Decision

Use [CycloneDX 1.6 JSON](https://cyclonedx.org/docs/1.6/json/) for the locked server inputs. A single implementation produces both the CLI output and the development build inventory. Keep UTF-8, one trailing LF, sorted references and dependency lists, and omit timestamps and random IDs. No package manager, network connection or server execution is needed for generation.

`aion sbom [DIR] [--json]` writes the inventory to stdout. `aion sbom [DIR] --check FILE [--json]` regenerates it and compares the exact bytes, including whitespace. Success returns a JSON receipt with scope sbom-check, the SHA-256 digest and verified=false. A mismatch returns E-SBOM-001. An incomplete dependency graph returns E-SBOM-002. The existing server, semantic, lock and runtime review checks apply. The input must be a regular file. Use a binary-safe redirect.

## Inventory boundary

- The application is metadata.component. AION nodes use aion:NAME references, source and manifest hashes from the normalized project lock, and local dependency edges. The application also depends on cargo:aion-server.
- The embedded runtime records its manifest and source digests. External Cargo components carry package URLs, archive SHA-256 checksums and the license expressions from the [reviewed inventory](0031-server-audit.md). A missing local license is left unspecified.
- The Cargo graph covers every platform in the runtime lock, including build dependencies. Both resolvers currently accept one version per name within each namespace. Leaf nodes have empty dependsOn arrays.
- Metadata identifies the target, inventory scope and both normalized lockfile digests. The [build report](../../schemas/server-build.schema.json) version 1.1 binds the executable and sbom.cdx.json through their hashes. Both files and report.json are staged together. Version 1.0 reports remain readable.

## Validation and limits

[Offline tests](../../tests/sbom.py) reconstruct the graph from both lockfiles and check tampering. [Linux integration](../../tests/server_http.py) compares the build output with the standalone command. [Schema validation](../../tests/conformance/cyclonedx.ps1) uses the [pinned upstream revision](https://github.com/CycloneDX/specification/tree/55343ba19dee1785acf1ce9191540d5fd7b590db/schema) with SHA-256 checks on the BOM, SPDX and JSF schemas. Use -SchemaDirectory for a local copy. The Ubuntu workflow retains the cart example's inventory, project lock and build report for 14 days.

The inventory describes build inputs. It cannot establish which code was linked into an executable, enumerate OS packages, authenticate the build or certify an image. Image inventory, signing and provenance remain open.

## E16 local image

`aion package oci [DIR] --product server --arch amd64|arm64 [--json]` requires a locked server and a trusted, isolated, non-root [native Linux GNU host](0027-linux-server-targets.md). Keep the configured loopback port free. Installations are outside this command. Use the development prerequisites plus static glibc development archives, GNU readelf and GNU tar.

The CLI resolves the graph and checks the reviewed inventory. It builds offline with static CRT, strips symbols, remaps the scratch path and fixes SOURCE_DATE_EPOCH to zero. GNU readelf must identify a loadable ELF64 for the selected architecture without an interpreter or NEEDED entries. The [server checks](0032-server-tests.md) execute that exact binary before packaging. Failure prevents promotion of the staging directory.

The CLI writes an [OCI image layout](https://github.com/opencontainers/image-spec/blob/v1.1.1/image-layout.md) directly into image.tar. The scratch filesystem has one uncompressed layer containing /server with mode 0555. The image uses UID and GID 65532, SIGTERM and no shell, compiler or base image. A Docker-compatible manifest references the same configuration and layer. The tag derives from the binary digest. Use the full manifest digest for image identity. Lock and SBOM hashes are embedded as labels.

The [report](../../schemas/server-oci.schema.json) gives a project-relative archive path, hashes, digests and passed checks. Keep the adjacent sbom.cdx.json and report.json. The CLI never calls Docker or pushes an image. This is an unsigned local experiment. A release still requires advisory checks, review of static library distribution and licensing, image analysis, signatures and approval.

[Integration tests](../../tests/oci.py) compare two builds on the same host and inspect the layer before running the extracted executable. The hosted Ubuntu workflow additionally loads the archive into Docker and tests a read-only container with dropped capabilities, no new privileges and memory and PID limits. Host networking is confined to the disposable Linux runner so it can reach the loopback-only health endpoint. Publishing a port alone cannot expose this listener. The default image runs the HTTP server. Worker storage, external ingress, multi-architecture indexes and Kubernetes remain separate work.
