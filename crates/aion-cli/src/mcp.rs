//! Local MCP adapter. Modern calls carry their own version and capabilities.
//! Only the legacy handshake has session state. No requests are queued.
mod snapshot;
mod tools;

use serde_json::{Value, json};
use snapshot::Snapshots;
use std::{
    io::{self, BufRead, Read, Write},
    time::{Duration, Instant},
};

const CURRENT: &str = "2026-07-28";
const LEGACY: &str = "2025-11-25";
const VERSION: &str = "io.modelcontextprotocol/protocolVersion";
const CAPS: &str = "io.modelcontextprotocol/clientCapabilities";
const CLIENT: &str = "io.modelcontextprotocol/clientInfo";
const FRAME_LIMIT: usize = 65536;

pub(super) fn serve(workspace: Option<&str>, workflow: Option<&str>) -> Result<(), &'static str> {
    let snapshots = Snapshots::load(workspace, workflow)?;
    run(snapshots).map_err(|_| "MCP stdio failure")
}

fn run(snapshots: Snapshots) -> io::Result<()> {
    let mut session = Session {
        snapshots,
        ..Session::default()
    };
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut frame = Vec::new();
    loop {
        frame.clear();
        let size = input
            .by_ref()
            .take(FRAME_LIMIT as u64 + 1)
            .read_until(b'\n', &mut frame)?;
        if size == 0 {
            return Ok(());
        }
        let response = if !frame.ends_with(b"\n") {
            if size > FRAME_LIMIT {
                input.skip_until(b'\n')?;
                error(None, -32600, "Frame exceeds 64 KiB")
            } else {
                error(None, -32700, "Expected newline")
            }
        } else if let Ok(request) = serde_json::from_slice(&frame) {
            let Some(response) = session.handle(request) else {
                continue;
            };
            response
        } else {
            error(None, -32700, "Parse error")
        };
        serde_json::to_writer(&mut output, &response)?;
        output.write_all(b"\n")?;
        output.flush()?;
    }
}

fn error(id: Option<&Value>, code: i32, message: &str) -> Value {
    let mut reply = json!({"jsonrpc":"2.0","error":{"code":code,"message":message}});
    if let Some(id) = id {
        reply["id"] = id.clone();
    }
    reply
}

fn valid_info(info: &Value) -> bool {
    info["name"].is_string() && info["version"].is_string()
}

#[derive(Default, PartialEq)]
enum LegacyState {
    #[default]
    New,
    Waiting,
    Ready,
}

#[derive(Default)]
struct Session {
    snapshots: Snapshots,
    legacy: LegacyState,
    calls: Option<(Instant, u8)>,
}

impl Session {
    fn allow_call(&mut self, now: Instant) -> bool {
        let (start, count) = self.calls.get_or_insert((now, 0));
        if now.duration_since(*start) >= Duration::from_secs(1) {
            *start = now;
            *count = 0;
        }
        if *count >= 60 {
            return false;
        }
        *count += 1;
        true
    }

    fn handle(&mut self, request: Value) -> Option<Value> {
        let id = request
            .get("id")
            .filter(|v| v.is_string() || v.is_i64() || v.is_u64());
        let method = request["method"].as_str();
        if request["jsonrpc"] != "2.0"
            || method.is_none()
            || request.get("result").is_some()
            || request.get("error").is_some()
        {
            return Some(error(id, -32600, "Invalid request"));
        }
        let method = method?;
        let empty = json!({});
        let params = request.get("params").unwrap_or(&empty);
        let meta = params.get("_meta").unwrap_or(&empty);
        let modern = method == "server/discover"
            || [VERSION, CAPS, CLIENT]
                .iter()
                .any(|k| meta.get(*k).is_some());
        let valid = params.is_object() && meta.is_object();
        if request.get("id").is_none() {
            if method == "notifications/initialized"
                && valid
                && !modern
                && self.legacy == LegacyState::Waiting
            {
                self.legacy = LegacyState::Ready;
            }
            // Cancellation arrives after the previous synchronous reply.
            return None;
        }
        let Some(id) = id else {
            return Some(error(None, -32600, "Invalid request ID"));
        };
        let invalid = || Some(error(Some(id), -32602, "Invalid params"));
        if !valid {
            return invalid();
        }
        if modern {
            let Some(version) = meta[VERSION].as_str() else {
                return invalid();
            };
            if version != CURRENT {
                let mut reply = error(Some(id), -32022, "Unsupported protocol version");
                reply["error"]["data"] = json!({"supported":[CURRENT,LEGACY],"requested":version});
                return Some(reply);
            }
            if !meta[CAPS].is_object() || meta.get(CLIENT).is_some_and(|v| !valid_info(v)) {
                return invalid();
            }
        }
        let info = json!({"name":"aion","version":env!("CARGO_PKG_VERSION")});
        let mut result = match method {
            "server/discover" => json!({
                "supportedVersions":[CURRENT,LEGACY], "capabilities":{"tools":{}}
            }),
            "initialize" if !modern => {
                if self.legacy != LegacyState::New {
                    return Some(error(Some(id), -32600, "Already initialized"));
                }
                if !params["protocolVersion"].is_string()
                    || !params["capabilities"].is_object()
                    || !valid_info(&params["clientInfo"])
                {
                    return invalid();
                }
                self.legacy = LegacyState::Waiting;
                json!({"protocolVersion":LEGACY,"capabilities":{"tools":{}},"serverInfo":info})
            }
            "ping" if !modern => json!({}),
            _ if !modern && self.legacy != LegacyState::Ready => {
                return Some(error(
                    Some(id),
                    -32602,
                    "Provide MCP request metadata or complete initialization",
                ));
            }
            "tools/list" if params.get("cursor").is_none() => {
                json!({"tools":tools::list(&self.snapshots)})
            }
            "tools/list" => return invalid(),
            "tools/call" => {
                if !self.allow_call(Instant::now()) {
                    return Some(error(
                        Some(id),
                        1001,
                        "Tool call limit reached. Retry in one second",
                    ));
                }
                match tools::call(params, &self.snapshots) {
                    Ok(result) => result,
                    Err(message) => return Some(error(Some(id), -32602, message)),
                }
            }
            _ => return Some(error(Some(id), -32601, "Method not found")),
        };
        if modern {
            result["resultType"] = json!("complete");
            result["_meta"] = json!({"io.modelcontextprotocol/serverInfo":info});
            if matches!(method, "server/discover" | "tools/list") {
                // Catalogs depend on the subprocess's startup authorization.
                result["ttlMs"] = json!(0);
                result["cacheScope"] = json!("private");
            }
        }
        Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
    }
}

#[test]
fn call_limit_resets_after_one_second() {
    let mut session = Session::default();
    let now = Instant::now();
    for _ in 0..60 {
        assert!(session.allow_call(now));
    }
    assert!(!session.allow_call(now + Duration::from_millis(999)));
    assert!(session.allow_call(now + Duration::from_secs(1)));
}
