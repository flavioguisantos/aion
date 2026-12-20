//! Exercise only the freshly built private executable, never a project-supplied binary.
use super::{MANIFEST, Result, invalid};
use serde_json::{Value, json};
use std::{
    io::{self, BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpStream},
    path::Path,
    process::{Child, Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

fn request(
    address: SocketAddr,
    method: &str,
    path: &str,
    status: u16,
    body: Value,
) -> io::Result<()> {
    let limit = Duration::from_secs(3);
    let mut stream = TcpStream::connect_timeout(&address, limit)?;
    stream.set_write_timeout(Some(limit))?;
    stream.set_read_timeout(Some(limit))?;
    write!(
        stream,
        "{method} {path} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: 0\r\n\r\n"
    )?;
    let mut raw = String::new();
    stream.take(16385).read_to_string(&mut raw)?;
    if raw.len() <= 16384
        && let Some((headers, content)) = raw.split_once("\r\n\r\n")
        && headers.starts_with(&format!("HTTP/1.1 {status} "))
        && headers
            .lines()
            .any(|h| h.eq_ignore_ascii_case("content-type: application/json"))
        && serde_json::from_str::<Value>(content)? == body
    {
        return Ok(());
    }
    Err(io::ErrorKind::InvalidData.into())
}

pub(super) fn exercise(
    work: &Path,
    executable: &Path,
    config: &Value,
) -> Result<Vec<&'static str>> {
    let fail = |message: &str| invalid(MANIFEST, "E-SERVER-004", message);
    let startup = || fail("Server failed to start on the declared loopback address");
    let child = Command::new(executable)
        .current_dir(work)
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| startup())?;
    let mut server = Server(child);
    let stdout = server.0.stdout.take().ok_or_else(startup)?;
    let (tx, rx) = mpsc::channel();
    thread::Builder::new()
        .spawn(move || {
            for line in BufReader::new(stdout.take(4096)).lines().take(3) {
                let Some(event) = line
                    .ok()
                    .and_then(|s| serde_json::from_str::<Value>(&s).ok())
                else {
                    break;
                };
                if tx.send(event).is_err() {
                    break;
                }
            }
        })
        .map_err(|_| startup())?;
    let event = rx
        .recv_timeout(Duration::from_secs(5))
        .map_err(|_| startup())?;
    let address = |v: &Value| {
        v.as_str()
            .and_then(|s| s.parse::<SocketAddr>().ok())
            .ok_or_else(startup)
    };
    let declared = address(&config["network_listen"])?;
    let actual = address(&event["address"])?;
    if event["event"] != "listening"
        || actual.ip() != declared.ip()
        || actual.port() == 0
        || (declared.port() != 0 && declared != actual)
    {
        return Err(startup());
    }
    let mut passed = Vec::new();
    for (i, name) in ["health", "readiness", "startup"].into_iter().enumerate() {
        let path = config["probe_paths"][i].as_str().ok_or_else(startup)?;
        request(actual, "GET", path, 200, json!({"status":"ok"}))
            .map_err(|_| fail(&format!("Server {name} probe failed")))?;
        passed.push(name);
    }
    let (status, error) = if config["cart"] == true {
        (400, "invalid_cart")
    } else {
        (404, "not_found")
    };
    request(
        actual,
        "POST",
        "/cart/quote",
        status,
        json!({"error":error}),
    )
    .map_err(|_| fail("Unexpected cart route response"))?;
    passed.push("cart_route");

    let shutdown = || fail("Server failed to drain and exit after SIGTERM");
    let signal = Command::new("/bin/kill")
        .env_clear()
        .arg("-TERM")
        .arg(server.0.id().to_string())
        .output()
        .map_err(|_| shutdown())?;
    if !signal.status.success() {
        return Err(shutdown());
    }
    let deadline = Instant::now()
        + Duration::from_millis(config["grace_ms"].as_u64().ok_or_else(shutdown)? + 2000);
    for expected in ["draining", "stopped"] {
        let event = rx
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .map_err(|_| shutdown())?;
        if event["event"] != expected {
            return Err(shutdown());
        }
    }
    loop {
        if let Some(status) = server.0.try_wait().map_err(|_| shutdown())? {
            if !status.success() {
                return Err(shutdown());
            }
            break;
        }
        if Instant::now() >= deadline {
            return Err(shutdown());
        }
        thread::sleep(Duration::from_millis(10));
    }
    passed.push("sigterm");
    Ok(passed)
}
