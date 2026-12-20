//! Loopback-only HTTP adapter for AION's experimental Linux server target.
#![cfg(target_os = "linux")]

use http_body_util::Full;
use hyper::{
    Method, Response, StatusCode, body::Bytes, header, server::conn::http1, service::service_fn,
};
use hyper_util::rt::TokioIo;
use std::{convert::Infallible, io, net::Ipv4Addr, time::Duration};
use tokio::{
    net::TcpListener,
    signal::unix::{SignalKind, signal},
    task::JoinSet,
    time::timeout,
};

pub type Health = fn() -> Result<bool, &'static str>;

#[derive(Clone, Copy)]
pub struct Config {
    pub port: u16,
    pub max_connections: usize,
    pub grace_ms: u64,
    pub paths: [&'static str; 3],
}

fn reply(method: &Method, path: &str, paths: [&str; 3], health: Health) -> Response<Full<Bytes>> {
    let (status, body) = if !paths.contains(&path) {
        (StatusCode::NOT_FOUND, "{\"error\":\"not_found\"}\n")
    } else if method != Method::GET {
        (
            StatusCode::METHOD_NOT_ALLOWED,
            "{\"error\":\"method_not_allowed\"}\n",
        )
    } else if path == paths[2] || health() == Ok(true) {
        (StatusCode::OK, "{\"status\":\"ok\"}\n")
    } else {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            "{\"status\":\"unavailable\"}\n",
        )
    };
    let mut builder = Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::CACHE_CONTROL, "no-store");
    if status == StatusCode::METHOD_NOT_ALLOWED {
        builder = builder.header(header::ALLOW, "GET");
    }
    builder
        .body(Full::new(Bytes::from_static(body.as_bytes())))
        .expect("fixed response headers")
}

async fn serve(config: Config, health: Health) -> io::Result<()> {
    let mut term = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, config.port)).await?;
    let mut tasks = JoinSet::new();
    println!(
        "{{\"event\":\"listening\",\"address\":\"{}\"}}",
        listener.local_addr()?
    );
    loop {
        tokio::select! {
            biased;
            _ = term.recv()=>break,
            _ = interrupt.recv()=>break,
            Some(result) = tasks.join_next(), if !tasks.is_empty()=>{result?;}
            client = listener.accept(), if tasks.len()<config.max_connections=>{
                let (stream,_)=client?;
                tasks.spawn(async move {
                    let service=service_fn(move |req:hyper::Request<hyper::body::Incoming>|async move{
                        Ok::<_,Infallible>(reply(req.method(),req.uri().path(),config.paths,health))
                    });
                    let conn=http1::Builder::new().keep_alive(false).max_headers(32).max_buf_size(16384)
                        .serve_connection(TokioIo::new(stream),service);
                    let _=timeout(Duration::from_secs(5),conn).await;
                });
            }
        }
    }
    drop(listener);
    println!("{{\"event\":\"draining\",\"active\":{}}}", tasks.len());
    let drain = async {
        while let Some(result) = tasks.join_next().await {
            result?;
        }
        Ok::<(), io::Error>(())
    };
    match timeout(Duration::from_millis(config.grace_ms), drain).await {
        Ok(done) => done?,
        Err(_) => {
            tasks.shutdown().await;
            eprintln!("{{\"event\":\"drain_timeout\"}}");
        }
    }
    println!("{{\"event\":\"stopped\"}}");
    Ok(())
}

pub fn run(config: Config, health: Health) -> io::Result<()> {
    let status = std::fs::read_to_string("/proc/self/status")?;
    let uid = status
        .lines()
        .find_map(|s| s.strip_prefix("Uid:"))
        .and_then(|s| s.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u32>().ok());
    if matches!(uid, None | Some(0)) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "non-root user required",
        ));
    }
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(serve(config, health))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn probes_fail_closed_and_startup_is_independent() {
        let paths = ["/live", "/ready", "/started"];
        let get = |path: &str, check: Health| reply(&Method::GET, path, paths, check).status();
        assert_eq!(get("/live", || Ok(true)), 200);
        assert_eq!(get("/live", || Err("failed")), 503);
        assert_eq!(get("/ready", || Ok(false)), 503);
        assert_eq!(get("/started", || Ok(false)), 200);
        assert_eq!(get("/healthz", || Ok(true)), 404);
        assert_eq!(
            reply(&Method::POST, "/live", paths, || Ok(true)).status(),
            405
        );
    }
}
