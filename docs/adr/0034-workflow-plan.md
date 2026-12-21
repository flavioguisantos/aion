# ADR-0034 — Deterministic workflow planning

Status — Accepted for the experimental M5 planner (E23)

## Decision

`aion workflow plan [--ui] [--database] [--infrastructure] [--public-docs]` turns an explicitly declared change scope into an agent workflow proposal. The planner uses the [nine-role catalog](../../AION/plano/08_AGENTES.md) and the [selection criteria](../../AION/plano/27_MCP_CONTRATO.md#272-seleção-dinâmica-dos-nove-agentes). Run it again when the scope changes.

| Flag | Selects | Declare when the change affects |
| --- | --- | --- |
| `--ui` | `ux_designer` | Screens, navigation, interaction or accessibility |
| `--database` | `database_specialist` | Data persistence, queries or migrations |
| `--infrastructure` | `devops` | Infrastructure, CI, containers or deployment configuration |
| `--public-docs` | `technical_writer` | Public APIs, commands, installation instructions or documented behavior |

The flags are optional and order-independent. The internal parser correction scenario selects the analyst, architect, developer, QA and security and release roles. A change that declares all four areas selects all nine.

## JSON contract

Exit 0 writes a plan to stdout with `schema_version: "1.0"`, `scope: "workflow.plan"`, `planning_only: true`, an empty `permissions` array, and four booleans in `signals` corresponding to the flags (`ui`, `database`, `infrastructure`, `public_docs`).

The `roles` array lists all nine roles. Each entry has `role`, `selected`, `reason`, `depends_on`, `deliverables` and `gates`. Selected roles appear after all their direct dependencies. Skipped roles include a reason and empty dependency, deliverable and gate arrays.

| Role | Direct dependencies when selected |
| --- | --- |
| `analyst` | None |
| `architect` | Analyst |
| `ux_designer` | Architect |
| `database_specialist` | Architect |
| `developer` | Architect and any selected UX and database specialists |
| `devops` | Developer |
| `technical_writer` | Developer |
| `qa` | Developer and any selected UX and database specialists |
| `security_release` | QA and any selected DevOps and technical writer roles |

A duplicate flag or an unsupported argument exits with 2. The JSON response contains `schema_version: "1.0"`, `scope: "workflow.plan"` and a `diagnostics` array with code `E-USAGE-001`. Successful and failed requests write to stdout.

## Limits

Planning uses only command-line flags. The CLI performs no filesystem inspection or writes, process launches, network calls or model calls. The graph describes review gates for future execution. Persisted execution state, permissions, approval tracking, time and cost budgets, retries and MCP integration are outside E23.

E24 adds [local state and manual transitions](0035-workflow-state.md) through separate subcommands.
