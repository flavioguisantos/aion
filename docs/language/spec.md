# AION v0 · Static checker 0.2 with experimental M3 extensions

The checker validates a single file or local project. It never executes a program. The [0.1 baseline](../../AION/design/V0_DECISIONS.md) remains available with `--syntax-only` for files. See [ADR-0028](../adr/0028-static-check.md).

## Grammar

```ebnf
program   = "module", id, ";", { import }, function, { function }, EOF ;
import    = "import", id, ":", ":", name, ";" ;
function  = [ "pub" ], "fn", name, "(", [ param, { ",", param } ], ")",
            "->", type, [ effects ], "{", { statement }, exit, "}" ;
effects   = "effects", "[", [ effect, { ",", effect } ], "]" ;
effect    = "network" | "filesystem" | "environment" | "process" | "clock" | "random" ;
param     = name, ":", (type | "&", [ "mut" ], "Resource") ;
type      = "i32" | "bool" | "Resource" ;
statement = ("let" | "var"), name, [ ":", type ], "=", expr, ";"
          | "reject", expr, "with", code, ";"
          | name, "=", expr, ";" ;
code      = uppercase, { uppercase | digit | "_" } ;
exit      = "return", expr, ";" | "if", expr, branch, "else", branch ;
branch    = "{", "return", expr, ";", "}" ;
expr      = ordering, { "==", ordering } ;
ordering  = sum, { "<", sum } ;
sum       = product, { ("+" | "-"), product } ;
product   = primary, { "*", primary } ;
primary   = integer | "true" | "false" | "(", expr, ")"
          | name, [ "(", [ arg, { ",", arg } ], ")" ] ;
arg       = expr | "&", [ "mut" ], name ;
name      = id - ("true" | "false") ;
```

The common lexical rules for id and integer appear below. Operators at the same precedence associate left. Expression parsing and tree height are bounded at 32 levels (`E-PARSE-002`). Grammar 0.2 reports the first syntax failure. In statement position, an identifier followed by assignment is an assignment, even for `var` or `if`. Use a different local or function name if migrating a baseline declaration named `true` or `false`.

## Semantics

- Collect signatures before bodies. Forward calls and recursion are allowed. Each function has its own parameter and local namespace, separate from function names. No entry point is required for checking.
- Check initializers before introducing bindings. A duplicate keeps the first declaration. Parameters and `let` are immutable. Only `var` may be reassigned. Infer local types from initializers when annotations are omitted.
- Require exact argument counts and types. Arithmetic and less-than take i32 operands. Arithmetic returns i32. Comparisons return bool. Equality requires two scalar operands of the same type. Both branches must return the declared type and the condition must be bool.
- Unknown values suppress dependent type mismatches. Collect up to 32 semantic diagnostics in pass order and sort by start, end and code. Related positions identify the declaration, transfer, active loan or effect in the same file.

| Code | Meaning |
|---|---|
| E-RESOLVE-001 | Unknown local or use before declaration |
| E-RESOLVE-002 | Duplicate declaration |
| E-RESOLVE-003 | Unknown function |
| E-MUT-001 | Assignment to an immutable binding |
| E-CALL-001 | Incorrect argument count |
| E-TYPE-001 | Incompatible types |
| E-OWN-001 | Use after move |
| E-OWN-002 | Move or conflicting loan during a borrow |
| E-OWN-003 | Invalid borrow or use of a borrowed parameter as an owned value |
| E-EFFECT-001 | Missing declared effect at a call |
| E-IMPORT-001 | Missing direct dependency or import in standalone file mode |
| E-IMPORT-002 | Function absent or private |
| E-IMPORT-003 | A dependency lacks a required target |
| E-MANIFEST-001 | Invalid TOML or unsupported manifest |
| E-PACKAGE-001 | Package or aggregate source limit exceeded |
| E-PACKAGE-002 | Module and package names disagree |
| E-PACKAGE-003 | Dependency cycle |
| E-LOCK-001 | Missing or stale lockfile |
| E-IO-003 | Inaccessible, oversized or unsupported project file |
| E-PARSE-003 | Invalid rejection label |
| E-PROFILE-001 | Dependency exceeds the consumer profile |
| E-PROFILE-002 | Effects require std |
| E-TARGET-001 | Probe requires a declared target of a std CLI |
| E-LINK-001 | Missing entry, unsupported operation or expansion limit |

### Domain rejection

`reject quantity < 0 with NEGATIVE_QUANTITY;` requires a bool expression and a label of 1–48 uppercase ASCII letters, digits or underscores starting with a letter. A true condition immediately ends evaluation with `E-DOMAIN-NEGATIVE_QUANTITY`. Guards run in source order. A false condition continues. The scalar probe supports less-than guards only. Domain results are runtime output, separate from compiler diagnostics.

### Local imports

Write `import pricing::total;` after the module declaration and call `total(3, 125)`. Only public functions in declared direct libraries are visible through imports. Imported names share the function namespace. Collisions are errors. Type, ownership and effect checks apply across modules. Related call diagnostics point to the local import. Standalone file mode never resolves dependencies.

### M3 ownership and effects

- Copy i32 and bool. A Resource is opaque and enters through a parameter or call. Reading an owner by value moves it, including binding, assignment, argument passing and return. Evaluate left to right. Assignment evaluates its right side first and restores a mutable destination. Each terminal branch starts with the state after evaluating the condition.
- Borrow only as a direct argument. Shared loans may overlap. Exclusive loans require a mutable owner or exclusive parameter. A loan ends when that call completes, including evaluation of later arguments. Reborrow parameters explicitly. References cannot be stored or returned. In a borrow, mut immediately after & is a modifier.
- Effects are explicit upper bounds. Omission means the empty set. Each call requires the entire declared set of its callee, even on an unreachable branch. Repeated and unknown effects are syntax errors. See [memory](../adr/0003-memory.md) and [capabilities](../adr/0005-capabilities.md).
- The single-module [resource probe](../adr/0003-memory.md) releases each remaining owner at scope exit, including domain failures and checked overflow. A successful replacement drops the previous live value. Moved values are released by the new owner. External I/O and permission enforcement remain pending.

The checker verifies literal range but does not evaluate arithmetic, prove termination or check dynamic overflow. [Cart example](../../tests/compile-pass/cart.aion) · [Duplicate declaration](../../tests/compile-fail/duplicate.aion)

## Syntax 0.1 and shared lexical rules

```ebnf
program = "module", id, ";", "pub", "fn", id, "(", ")", "->", "i32",
          "{", { binding }, "return", atom, ";", "}", EOF ;
binding = "let", id, "=", atom, ";" ;
atom    = id | integer ;
integer = digit, { digit } ;
id      = (letter | "_"), { letter | digit | "_" } ;
letter  = "A"…"Z" | "a"…"z" ;
digit   = "0"…"9" ;
```

Use UTF-8 without BOM. Tokens use maximal matches. The words `module`, `pub`, `fn`, `i32`, `let` and `return` are reserved. Integers are decimal 0 through 2147483647, with leading zeros permitted. Skip spaces, tabs, CR, LF, CRLF and `//` through line end. Unicode is permitted in comments. Lines and Unicode scalar columns start at 1, tabs count once and end offsets are exclusive.

[Valid example](../../templates/cli/src/main.aion) · [Missing terminator](../../tests/compile-fail/semicolon.aion)

`E-LEX-001` identifies an unsupported character, `002` an out-of-range number and `003` invalid UTF-8. `E-PARSE-001` indicates an expected token. Recovery inserts up to 16 missing statement terminators for analysis at a following let, return or closing brace. One further fatal error stops analysis. No source is rewritten.

## CLI

- `aion workflow plan [--ui] [--database] [--infrastructure] [--public-docs]` prints a deterministic JSON proposal for the affected roles and their dependencies. The proposal grants no permissions. Invalid arguments return 2. See the [workflow plan contract](../adr/0034-workflow-plan.md).
- `aion workflow init DIR [scope flags]` initializes a local workflow. `aion workflow status DIR` reads its state. `aion workflow transition DIR ROLE STATE --revision N` records a manual state change after checking the expected revision and role dependencies. A transition to `passed` requires `--evidence NUMBER=ID` for each gate. See the [workflow state](../adr/0035-workflow-state.md) and [evidence contracts](../adr/0036-workflow-evidence.md).

- `aion mcp serve --transport stdio` serves the [read-only MCP catalog](../adr/0006-mcp-boundary.md). Each UTF-8 line carries one JSON-RPC 2.0 message. The default tools `language.spec`, `target.list` and `target.inspect` use data bundled at build time. On Windows and Linux, `--workspace ABSOLUTE_DIRECTORY` authorizes a startup snapshot of `aion.toml` for `project.inspect`. `--workflow ABSOLUTE_DIRECTORY` authorizes a startup snapshot of `workflow.json` for `workflow.report`. Both tools accept empty arguments. Close stdin for a successful exit. Invalid CLI arguments return 2. Snapshot and transport failures return 3.

- `aion probe FILE emit-resource` prints a checked Rust module for a trusted host. It accepts one import-free, effect-free AION file up to 32 KiB and 64 functions. Recursion and call graphs exceeding 4096 invocations per entry, counting both branches, produce E-RESOURCE-001. The host provides `aion::Resource<T>`. Public functions become `aion::aion_NAME<T>` returning Rust Result values. The command emits no code on validation failure. It does not run a compiler or program.

- For CLI products, `aion test [DIR] --target TARGET [--json]` checks the locked [test vectors](../../examples/shared-cart/release-tests.json) in the reference interpreter. JSON success returns schema_version 1.0, scope reference, target and tests count.
- For server products, `aion test [DIR] --target linux-x86_64|linux-arm64 [--json]` compiles and executes [five local checks](../adr/0032-server-tests.md) on an isolated Linux GNU host. Success returns a [server test report](../../schemas/server-test.schema.json). E-SERVER-004 indicates a runtime check failure.
- `aion build [DIR] --profile release --target TARGET [--json]` runs the [local gate](../adr/0021-release-gate.md) on an isolated Linux x86_64 host. Success creates an unsigned candidate under `out/cli/TARGET/release/RUN` relative to DIR. JSON success returns the [report](../../schemas/release-report.schema.json). Both commands default to the current directory. Failures use diagnostic JSON 1.1.
- E-SUITE-001 indicates missing or malformed cases. E-TEST-001 and E-TEST-002 identify reference and target mismatches. E-HOST-001 rejects unsupported hosts. E-BUILD-001 covers tool errors and timeouts, E-BUILD-002 unexpected format and E-BUILD-003 changed inputs or unequal binaries.

- `aion probe DIR --target TARGET eval [integers...]` evaluates a locked [scalar project](../adr/0023-library-profiles.md) in the reference interpreter. It prints a decimal result, a domain error or E-OVERFLOW. All three are successful evaluations. Invalid argument lists exit with status 2.
- `aion probe DIR --target TARGET emit` prints Rust for the target adapter. Compile and run trusted fixtures only in isolation. Probe output does not support --json.

- `aion check DIR [--locked] [--json]` checks the [local graph](../adr/0007-package-integrity.md) without writing. A missing lock is allowed only for a project with no dependencies and without `--locked`. Existing locks must match.
- `aion lock DIR [--json]` validates the full graph before creating or replacing `aion.lock`. Review source and manifest changes first. Both directory commands use semantic report 1.1.

- `aion new NAME [--template cli|server|cart-server] [--target linux-x86_64|linux-arm64]` creates `NAME/aion.toml` and `NAME/src/main.aion`. Use 1–64 ASCII letters, digits, underscores or hyphens, starting with a letter. Avoid reserved words. Hyphens become underscores in the module name.
- Only server templates accept an explicit target. The default is linux-x86_64. [Native builds](../adr/0027-linux-server-targets.md) require a matching Linux GNU host and manifest. E-BUILD-004 indicates an ELF architecture mismatch.
- The [cart-server](../adr/0024-cart-contract.md) template also creates packages/pricing and reserves pricing as a project name. E-SERVER-003 reports a missing pricing::total import, incompatible library profile or missing public quote(i32,i32,i32) -> i32 handler.
- Only a cart server may declare `worker_store = "receipts"` under capabilities.server. This enables [one local delivery](../adr/0030-local-worker.md) via `--worker ID` on the built executable. Other store paths fail with E-CAPABILITY-001.
- `aion package oci [DIR] --product server --arch amd64|arm64 [--json]` builds and tests a static server on isolated native Linux GNU and writes an [OCI archive](../adr/0016-server-sbom.md#e16-local-image). E-OCI-001 rejects an incompatible ELF. The [report](../../schemas/server-oci.schema.json) records the archive path and digests. DIR defaults to the current directory.
- `aion package oci-index --amd64 FILE --arm64 FILE --output DIRECTORY [--json]` combines two AION server archives into a [local OCI layout](../adr/0027-linux-server-targets.md#e18-local-multi-platform-index). E-OCI-002 rejects inconsistent inputs and E-OCI-003 rejects an occupied output. JSON success version 1.0 records the output path, index SHA-256 and platform descriptors.
- `aion package kubernetes [DIR] --product server --arch amd64|arm64 [--json]` produces a [local OCI image and Kubernetes manifests](../adr/0017-local-kubernetes.md). It requires `pod_ipv4 = true` under `[capabilities.server]`, a fixed loopback port from 1024 to 65535 and an updated lock. The [bundle report](../../schemas/server-kubernetes.schema.json) records the manifest path, exact SHA-256 and OCI report.
- Optional `metrics_listen = "127.0.0.1:PORT"` under `[capabilities.server]` exposes [Prometheus metrics](../adr/0017-local-kubernetes.md#application-metrics) on an independent fixed loopback port from 1024 to 65535. Invalid addresses and collisions with the declared application port raise E-CAPABILITY-001. The manifest digest covers the setting and `aion audit` reports it when enabled.
- `aion sbom [DIR] [--check FILE] [--json]` generates a [CycloneDX 1.6 inventory](../adr/0016-server-sbom.md) for a locked server or checks an existing file byte for byte. E-SBOM-001 reports a mismatch and E-SBOM-002 an incomplete graph. Server development builds include the inventory and its digest in report version 1.1.
- `aion audit [DIR] [--dependencies] [--capabilities] [--vulnerabilities INDEX] [--json]` checks locked server projects offline. Dependency and capability checks always run. The [audit contract](../adr/0031-server-audit.md) includes the [report schema](../../schemas/server-audit.schema.json). E-AUDIT-001 blocks audit and development builds when the runtime inventory differs from its review. The optional [OSV check](../adr/0033-server-advisories.md) emits version 1.1 and exits 1 for matches. E-AUDIT-002 rejects unavailable, stale or unsupported indexes.
- `aion build [DIR] --profile dev --target linux-x86_64|linux-arm64 [--json]` compiles a locked [local server](../adr/0010-http-lifecycle.md) on native Linux GNU without starting it. The [report](../../schemas/server-build.schema.json) identifies the ELF artifact relative to DIR. E-CAPABILITY-001 rejects missing or invalid listen permissions. E-SERVER-001 rejects invalid probe configuration and E-SERVER-002 rejects the wrong handler signature.
- `aion check FILE [--json] [--syntax-only]` accepts a regular file up to 1 MiB. JSON mode writes a single [report](../../schemas/diagnostic.schema.json) to stdout. Human diagnostics use stderr. Scope identifies the requested analysis even when reading or parsing fails. Default is `semantic` with version 1.1. Legacy is `syntax` with version 1.0.
- Exit 0 means accepted, 1 source error, 2 invalid usage or occupied name, 3 I/O or unavailable command, 4 resource limit. Errors without a source location have null range.

## Compatibility with 0.1 only

Only the six listed words are reserved. A module contains exactly one public function. Its name need not be `main`. Bindings are initialized with atoms and the final return is mandatory. The grammar includes no assignment, unary minus, calls, nullable suffixes or error propagation operators. The following is valid syntax, including the identifier `var`.

```text
module sample;
pub fn amount() -> i32 {
    let var = 375;
    return var;
}
```

Changing the binding to `var amount = 375;` produces `E-PARSE-001` in syntax-only mode. See [compatibility tests](../../crates/aion-syntax/tests/v0.rs).
