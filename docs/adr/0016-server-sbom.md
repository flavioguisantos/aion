# ADR-0016 — Server dependency SBOM

Status — E15 experimental subset of the OCI and supply chain plan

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
