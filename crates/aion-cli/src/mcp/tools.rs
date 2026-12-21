//! Closed catalog of in-memory queries. No paths or executable arguments.
use crate::project;
use serde_json::{Value, json};

const SPEC: &str = include_str!("../../../../docs/language/spec.md");
const TARGET_SCHEMA: &str = include_str!("../../../../schemas/target.schema.json");

pub(super) fn list() -> Value {
    let ids: Vec<_> = project::targets().map(|(id, _)| id).collect();
    let annotations = json!({"readOnlyHint":true, "openWorldHint":false});
    let empty = json!({"type":"object","properties":{},"additionalProperties":false});
    let descriptor: Value = serde_json::from_str(TARGET_SCHEMA).expect("bundled target schema");
    json!([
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
    ])
}

fn text(message: &str, failed: bool) -> Value {
    json!({"content":[{"type":"text","text":message}],"isError":failed})
}

fn structured(data: Value) -> Value {
    let mut result = text(&data.to_string(), false);
    result["structuredContent"] = data;
    result
}

pub(super) fn call(params: &Value) -> Result<Value, &'static str> {
    let empty = json!({});
    let args = params
        .get("arguments")
        .unwrap_or(&empty)
        .as_object()
        .ok_or("Expected arguments object")?;
    match params["name"].as_str().ok_or("Expected tool name")? {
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
