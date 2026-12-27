use serde_json::{Value, json};

#[allow(dead_code, reason = "ADR-0042 admission has only a synthetic caller")]
mod admission;
#[allow(dead_code, reason = "ADR-0043 models synthetic facts only")]
mod reservation;
pub(super) mod state;

const ANALYST: &str = "analyst";

fn signal(flag: &str) -> String {
    flag[2..].replace('-', "_")
}

struct Role {
    id: &'static str,
    flag: Option<&'static str>,
    reason: &'static str,
    depends_on: &'static [&'static str],
    deliverables: &'static [&'static str],
    gates: &'static [&'static str],
}

// Topological order. Dependencies on specialists apply only when selected.
const ROLES: [Role; 9] = [
    Role {
        id: ANALYST,
        flag: None,
        reason: "Every change needs verifiable requirements.",
        depends_on: &[],
        deliverables: &["Use cases", "Acceptance criteria", "Open questions"],
        gates: &[
            "Each requirement has a testable outcome.",
            "Critical questions are resolved.",
        ],
    },
    Role {
        id: "architect",
        flag: None,
        reason: "Every change needs a design and risk review.",
        depends_on: &[ANALYST],
        deliverables: &[
            "Architecture decision record",
            "Interface and capability contracts",
        ],
        gates: &["Affected modules, dependencies and risks are recorded."],
    },
    Role {
        id: "ux_designer",
        flag: Some("--ui"),
        reason: "UI changes require interaction and accessibility scenarios.",
        depends_on: &["architect"],
        deliverables: &[
            "User flows",
            "Component states",
            "Interaction and accessibility scenarios",
        ],
        gates: &["Each affected target has interaction and accessibility criteria for QA."],
    },
    Role {
        id: "database_specialist",
        flag: Some("--database"),
        reason: "Persistence changes require integrity and recovery checks.",
        depends_on: &["architect"],
        deliverables: &[
            "Data model and queries",
            "Indexes and migrations",
            "Integrity tests",
        ],
        gates: &["Integrity, migration and recovery tests pass on a disposable database."],
    },
    Role {
        id: "developer",
        flag: None,
        reason: "Every implementation needs local verification.",
        depends_on: &["architect", "ux_designer", "database_specialist"],
        deliverables: &["Code", "Unit tests", "Updated contracts"],
        gates: &["The project check and local tests pass."],
    },
    Role {
        id: "devops",
        flag: Some("--infrastructure"),
        reason: "Infrastructure changes require isolated pipeline and rollback validation.",
        depends_on: &["developer"],
        deliverables: &[
            "Environment and pipeline configuration",
            "Validation and rollback evidence",
        ],
        gates: &[
            "The pipeline passes in isolation.",
            "Rollback restores the previous environment.",
        ],
    },
    Role {
        id: "technical_writer",
        flag: Some("--public-docs"),
        reason: "Public changes require versioned guidance and verified examples.",
        depends_on: &["developer"],
        deliverables: &["Guides and reference", "Examples", "Release notes"],
        gates: &[
            "Examples pass against the documented version.",
            "Reference matches delivered behavior.",
        ],
    },
    Role {
        id: "qa",
        flag: None,
        reason: "Every implementation requires independent acceptance testing.",
        depends_on: &["developer", "ux_designer", "database_specialist"],
        deliverables: &[
            "Integration and regression tests",
            "Acceptance coverage and test results",
        ],
        gates: &[
            "All acceptance criteria and selected specialist scenarios are covered.",
            "All required tests pass.",
        ],
    },
    Role {
        id: "security_release",
        flag: None,
        reason: "Every change requires an independent security and release review.",
        depends_on: &["qa", "devops", "technical_writer"],
        deliverables: &[
            "Independent audit",
            "SBOM",
            "Build and package",
            "Release report",
        ],
        gates: &[
            "An independent reviewer verifies policy compliance.",
            "External actions require explicit human approval.",
        ],
    },
];

struct Plan {
    signals: serde_json::Map<String, Value>,
    roles: Vec<Value>,
}

fn select(flags: &[&str]) -> Option<Plan> {
    for (i, flag) in flags.iter().enumerate() {
        if flags[..i].contains(flag) || !ROLES.iter().any(|role| role.flag == Some(flag)) {
            return None;
        }
    }

    let mut signals = serde_json::Map::new();
    let mut selected = Vec::new();
    let mut roles = Vec::new();
    for role in &ROLES {
        if let Some(flag) = role.flag {
            let enabled = flags.contains(&flag);
            signals.insert(signal(flag), json!(enabled));
            if !enabled {
                roles.push(json!({
                    "role": role.id,
                    "selected": false,
                    "reason": format!("Scope does not include {flag}."),
                    "depends_on": [],
                    "deliverables": [],
                    "gates": [],
                }));
                continue;
            }
        }
        let dependencies: Vec<_> = role
            .depends_on
            .iter()
            .copied()
            .filter(|id| selected.contains(id))
            .collect();
        selected.push(role.id);
        roles.push(json!({
            "role": role.id,
            "selected": true,
            "reason": role.reason,
            "depends_on": dependencies,
            "deliverables": role.deliverables,
            "gates": role.gates,
        }));
    }
    Some(Plan { signals, roles })
}

pub(super) fn plan(flags: &[&str]) -> Option<Value> {
    let Plan { signals, roles } = select(flags)?;
    Some(json!({
        "schema_version": "1.0",
        "scope": "workflow.plan",
        "planning_only": true,
        "permissions": [],
        "signals": signals,
        "roles": roles,
    }))
}
