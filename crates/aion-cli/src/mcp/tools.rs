//! Closed catalog of in-memory queries. No paths or executable arguments.
use super::Snapshots;
use crate::project;
use serde_json::{Value, json};

const SPEC: &str = include_str!("../../../../docs/language/spec.md");
const TARGET_SCHEMA: &str = include_str!("../../../../schemas/target.schema.json");
const REPORT_SCHEMA: &str = include_str!("../../../../schemas/workflow-report.schema.json");

pub(super) fn list(snapshots: &Snapshots) -> Value {
    let ids: Vec<_> = project::targets().map(|(id, _)| id).collect();
    let annotations = json!({"readOnlyHint":true, "openWorldHint":false});
    let empty = json!({"type":"object","properties":{},"additionalProperties":false});
    let descriptor: Value = serde_json::from_str(TARGET_SCHEMA).expect("bundled target schema");
    let mut tools = json!([
        {
            "name":"language.spec",
            "description":"Read the AION language and CLI specification bundled with this binary as Markdown.",
            "inputSchema":empty, "annotations":annotations
        },
        {
            "name":"target.list",
            "description":"List experimental AION build target IDs, independent of the local host.",
            "inputSchema":empty, "annotations":annotations,
            "outputSchema":{
                "type":"object","additionalProperties":false,"required":["targets"],
                "properties":{"targets":{"type":"array","uniqueItems":true,"items":{"type":"string","enum":ids}}}
            }
        },
        {
            "name":"target.inspect",
            "description":"Read an experimental AION target descriptor, including host and SDK requirements.",
            "inputSchema":{
                "type":"object","additionalProperties":false,"required":["target"],
                "properties":{"target":{"type":"string","enum":ids}}
            },
            "annotations":annotations, "outputSchema":descriptor
        }
    ]);
    if snapshots.project.is_some() {
        tools.as_array_mut().unwrap().push(json!({
            "name":"project.inspect",
            "description":"Read validated project metadata and declared layout captured at startup. Files and dependencies are not resolved.",
            "inputSchema":empty, "annotations":annotations,
            "outputSchema":{
                "type":"object","additionalProperties":false,
                "required":["schema_version","name","version","edition","kind","profile","entry","targets","dependencies"],
                "properties":{
                    "schema_version":{"const":"1.0"},
                    "name":{"type":"string","pattern":"^[A-Za-z][A-Za-z0-9_-]{0,63}$"},
                    "version":{"const":"0.1.0"},
                    "edition":{"const":"v0"},
                    "kind":{"enum":["cli","lib","server"]},
                    "profile":{"enum":["core","alloc","std"]},
                    "entry":{"enum":["src/main.aion","src/lib.aion"]},
                    "targets":{"type":"array","minItems":1,"uniqueItems":true,"items":{"enum":ids}},
                    "dependencies":{"type":"array","maxItems":63,"uniqueItems":true,
                        "items":{"type":"string","pattern":"^[A-Za-z][A-Za-z0-9_]{0,63}$"}}
                }
            }
        }));
    }
    if snapshots.workflow.is_some() {
        let schema: Value =
            serde_json::from_str(REPORT_SCHEMA).expect("bundled workflow report schema");
        tools.as_array_mut().unwrap().push(json!({
            "name":"workflow.report",
            "description":"Read the manual workflow report captured at startup. Evidence and artifact IDs are unverified references.",
            "inputSchema":empty, "annotations":annotations, "outputSchema":schema
        }));
    }
    tools
}

fn text(message: &str, failed: bool) -> Value {
    json!({"content":[{"type":"text","text":message}],"isError":failed})
}

fn structured(data: Value) -> Value {
    let mut result = text(&data.to_string(), false);
    result["structuredContent"] = data;
    result
}

pub(super) fn call(params: &Value, snapshots: &Snapshots) -> Result<Value, &'static str> {
    let empty = json!({});
    let args = params
        .get("arguments")
        .unwrap_or(&empty)
        .as_object()
        .ok_or("Expected arguments object")?;
    let snapshot = |data: &Option<Value>| {
        let data = data.as_ref().ok_or("Unknown tool")?;
        if !args.is_empty() {
            return Ok(text("This tool accepts no arguments", true));
        }
        Ok(structured(data.clone()))
    };
    match params["name"].as_str().ok_or("Expected tool name")? {
        "project.inspect" => snapshot(&snapshots.project),
        "workflow.report" => snapshot(&snapshots.workflow),
        "language.spec" | "target.list" if !args.is_empty() => {
            Ok(text("This tool accepts no arguments", true))
        }
        "language.spec" => Ok(text(&SPEC.replace("\r\n", "\n"), false)),
        "target.list" => {
            let targets: Vec<_> = project::targets().map(|(id, _)| id).collect();
            Ok(structured(json!({"targets":targets})))
        }
        "target.inspect" => {
            if args.len() == 1
                && let Some(target) = args.get("target").and_then(Value::as_str)
                && let Some((_, descriptor)) = project::targets().find(|(id, _)| *id == target)
            {
                return Ok(structured(descriptor));
            }
            Ok(text("Pass only target with an ID from target.list", true))
        }
        _ => Err("Unknown tool"),
    }
}
