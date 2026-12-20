# ADR-0033 — Server dependency advisory matching

Status — E14 experimental

## Inputs and trust

Follow the [example](../../README.md#local-http-server) to download the public [OSV crates.io export](https://google.github.io/osv.dev/data/#per-ecosystem-downloads) from a trusted host over HTTPS. Only the ecosystem is requested. The CLI reads an operator-specified local index and never sends package names, sources or credentials.

[prepare_osv.py](../../tools/prepare_osv.py) reads the ZIP in memory without extracting files or running code. It rejects duplicate keys and IDs, skips withdrawn records and selects crates.io entries. Limits are 32 MiB compressed, 128 MiB total uncompressed, 2 MiB per entry, 50,000 entries and a 16 MiB index. The destination must be new. Keep the index outside untrusted projects. Retain the archive to reproduce the review.

The index records the ZIP digest and the newest modification timestamp across the export. The CLI rejects a future timestamp or an age over seven days. This is a local freshness policy. Neither timestamps nor hashes authenticate data or guarantee completeness. Use only trusted, unedited exports and indexes. The CI workflow fetches a new export on Linux for pushes and pull requests. Download, conversion or scan failure fails the job.

## Matching and result

`aion audit DIR --vulnerabilities INDEX --json` extends the [default checks](0031-server-audit.md) with version 1.1 of the [report](../../schemas/server-audit.schema.json). The runtime's reviewed Cargo.lock supplies package names and versions across all platforms. Local AION dependencies, the compiler workspace, system packages and container images are outside the advisory scan.

The matcher handles explicit versions and [OSV SEMVER ranges](https://ossf.github.io/osv-schema/) for stable three-part numeric releases. Ignore build metadata. Match introduced inclusively, fixed and limit exclusively, and last_affected inclusively. Support introduced zero, open ends, disjoint intervals and -0 boundaries. Reject unsupported ranges and versions on matching packages. Preserve distinct advisory IDs, including aliases. Deduplicate identical package, version and ID triples. Matches flag version exposure regardless of reachable functions, features or platform.

- Exit 0 with an empty findings array means no matches in the supplied index.
- Exit 1 with findings retains the full report. Review and update affected packages before release.
- Exit 1 with E-AUDIT-002 indicates unusable scan input. Other preflight errors retain their original diagnostics.
- Omitting --vulnerabilities preserves 1.0 and not_run. Neither mode issues release certification.

## E14 review

The same export matched serde_json 1.0.145 against [RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649.html), [RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650.html) and [RUSTSEC-2026-0659](https://rustsec.org/advisories/RUSTSEC-2026-0659.html). Both the CLI and server pin 1.0.157. The updated runtime inventory replaces ryu with zmij. [Offline tests](../../tests/osv.py) use synthetic advisories to exercise the command without network access.
