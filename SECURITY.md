# Security

This experimental checker accepts local source files and creates directories. Run it in an isolated workspace with trusted paths, no credentials and bounded resources. Do not run untrusted packages or generated programs. The checker does not enforce a sandbox.

Report issues privately to the maintainer with version, host, minimal sanitized input, observed result and expected result. A public disclosure channel is pending. Keep secrets and private sources out of reports. See the [threat model](docs/security/threat-model.md).
