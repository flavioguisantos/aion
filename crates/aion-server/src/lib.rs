//! HTTP and local delivery adapters for AION's Linux server target.
#![cfg(target_os = "linux")]

mod worker;

use http_body_util::{BodyExt, Full, Limited};
use hyper::{
    Method, Response, StatusCode, body::Bytes, header, server::conn::http1, service::service_fn,
};
use hyper_util::rt::TokioIo;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    convert::Infallible,
    fmt::Write as _,
    io,
    net::Ipv4Addr,
    sync::{
        Arc,
        atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed},
    },
    time::Duration,
};
use tokio::{
    net::TcpListener,
    signal::unix::{SignalKind, signal},
    task::JoinSet,
    time::timeout,
};

pub type Health = fn() -> Result<bool, &'static str>;
pub type Quote = fn(i32, i32, i32) -> Result<i32, &'static str>;

#[derive(Clone, Copy)]
pub struct Config {
    pub worker: bool,
    pub pod_ipv4: bool,
    pub metrics_port: Option<u16>,
    pub quote: Option<Quote>,
    pub port: u16,
    pub max_connections: usize,
    pub grace_ms: u64,
    pub paths: [&'static str; 3],
}

#[derive(Deserialize, serde::Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Line {
    product_id: i32,
    quantity: i32,
}

#[derive(Deserialize, serde::Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Cart {
    items: Vec<Line>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    total_cents: Option<i32>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    reference: Option<String>,
}

// Missing is allowed. Explicit null must not suppress a total comparison.
fn present<'de, T: Deserialize<'de>, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

type Problem = (StatusCode, &'static str);
fn calculate(bytes: &[u8], quote: Quote) -> Result<Value, Problem> {
    let cart = parse_cart(bytes)?;
    let total = evaluate(&cart, quote)?;
    Ok(cart_result(&cart, total))
}

fn parse_cart(bytes: &[u8]) -> Result<Cart, Problem> {
    let invalid = (StatusCode::BAD_REQUEST, "invalid_cart");
    // Serde structs also accept positional arrays. Require named fields at both levels.
    let shape: Value = serde_json::from_slice(bytes).map_err(|_| invalid)?;
    let items = shape
        .get("items")
        .and_then(Value::as_array)
        .ok_or(invalid)?;
    if !(1..=100).contains(&items.len()) || !items.iter().all(Value::is_object) {
        return Err(invalid);
    }
    let cart: Cart = serde_json::from_slice(bytes).map_err(|_| invalid)?;
    if cart
        .reference
        .as_ref()
        .is_some_and(|s| s.chars().count() > 64)
    {
        return Err(invalid);
    }
    Ok(cart)
}

fn evaluate(cart: &Cart, quote: Quote) -> Result<i32, Problem> {
    let mut total = 0;
    for item in &cart.items {
        total = quote(item.product_id, item.quantity, total)
            .map_err(|code| (StatusCode::UNPROCESSABLE_ENTITY, code))?;
    }
    if cart.total_cents.is_some_and(|claimed| claimed != total) {
        return Err((StatusCode::CONFLICT, "total_mismatch"));
    }
    Ok(total)
}

fn cart_result(cart: &Cart, total: i32) -> Value {
    let mut data = json!({"total_cents":total});
    if let Some(reference) = &cart.reference {
        data["reference"] = json!(reference);
    }
    data
}

const BODY_LIMIT: usize = 16 * 1024;
async fn cart_request(
    req: hyper::Request<hyper::body::Incoming>,
    quote: Quote,
) -> Result<Value, Problem> {
    if req.method() != Method::POST {
        return Err((StatusCode::METHOD_NOT_ALLOWED, "method_not_allowed"));
    }
    let headers = req.headers();
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if headers.contains_key(header::CONTENT_ENCODING)
        || headers.get_all(header::CONTENT_TYPE).iter().count() != 1
        || !content_type
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .eq_ignore_ascii_case("application/json")
    {
        return Err((StatusCode::UNSUPPORTED_MEDIA_TYPE, "expected_json"));
    }
    let too_large = (StatusCode::PAYLOAD_TOO_LARGE, "body_too_large");
    if headers
        .get(header::CONTENT_LENGTH)
        .and_then(|h| h.to_str().ok()?.parse::<u64>().ok())
        .is_some_and(|len| len > BODY_LIMIT as u64)
    {
        return Err(too_large);
    }
    let bytes = Limited::new(req.into_body(), BODY_LIMIT)
        .collect()
        .await
        .map_err(|error| {
            if error.is::<http_body_util::LengthLimitError>() {
                too_large
            } else {
                (StatusCode::BAD_REQUEST, "invalid_body")
            }
        })?
        .to_bytes();
    calculate(&bytes, quote)
}

async fn dispatch(
    req: hyper::Request<hyper::body::Incoming>,
    config: Config,
    health: Health,
) -> Response<Full<Bytes>> {
    if let Some(quote) = config.quote
        && req.uri().path() == "/cart/quote"
    {
        let (status, body) = match cart_request(req, quote).await {
            Ok(data) => (StatusCode::OK, data),
            Err((status, code)) => (status, json!({"error":code})),
        };
        let mut response = Response::builder()
            .status(status)
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::CACHE_CONTROL, "no-store");
        if status == StatusCode::METHOD_NOT_ALLOWED {
            response = response.header(header::ALLOW, "POST");
        }
        return response
            .body(Full::new(Bytes::from(body.to_string())))
            .expect("fixed response headers");
    }
    reply(req.method(), req.uri().path(), config.paths, health)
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

#[derive(Default)]
struct Metrics {
    responses: [AtomicU64; 5],
    active_connections: AtomicUsize,
}

impl Metrics {
    fn connection(self: &Arc<Self>) -> ActiveConnection {
        self.active_connections.fetch_add(1, Relaxed);
        ActiveConnection(self.clone())
    }

    fn record(&self, status: StatusCode) {
        if let Some(count) = self.responses.get(usize::from(status.as_u16() / 100 - 1)) {
            count.fetch_add(1, Relaxed);
        }
    }

    fn scrape(&self, method: &Method, path: &str) -> Response<Full<Bytes>> {
        let response = Response::builder().header(header::CACHE_CONTROL, "no-store");
        if path != "/metrics" {
            return response
                .status(StatusCode::NOT_FOUND)
                .body(Full::default())
                .expect("fixed response headers");
        }
        if method != Method::GET {
            return response
                .status(StatusCode::METHOD_NOT_ALLOWED)
                .header(header::ALLOW, "GET")
                .body(Full::default())
                .expect("fixed response headers");
        }
        let mut body = String::from(
            "# HELP aion_http_responses_total HTTP responses produced by the application listener, excluding probes.\n\
             # TYPE aion_http_responses_total counter\n",
        );
        for (class, count) in self.responses.iter().enumerate() {
            writeln!(
                body,
                "aion_http_responses_total{{status_class=\"{}xx\"}} {}",
                class + 1,
                count.load(Relaxed),
            )
            .expect("write to String");
        }
        write!(
            body,
            "# HELP aion_http_active_connections Active TCP connections on the application listener.\n\
             # TYPE aion_http_active_connections gauge\n\
             aion_http_active_connections {}\n",
            self.active_connections.load(Relaxed),
        )
        .expect("write to String");
        response
            .header(
                header::CONTENT_TYPE,
                "text/plain; version=0.0.4; charset=utf-8",
            )
            .body(Full::new(Bytes::from(body)))
            .expect("fixed response headers")
    }
}

struct ActiveConnection(Arc<Metrics>);

impl Drop for ActiveConnection {
    fn drop(&mut self) {
        self.0.active_connections.fetch_sub(1, Relaxed);
    }
}

fn http_connection() -> http1::Builder {
    let mut builder = http1::Builder::new();
    builder
        .keep_alive(false)
        .max_headers(32)
        .max_buf_size(16384);
    builder
}

async fn serve(config: Config, address: Ipv4Addr, health: Health) -> io::Result<()> {
    let mut term = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    let metrics_listener = match config.metrics_port {
        Some(port) => Some(TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await?),
        None => None,
    };
    let metrics = metrics_listener
        .as_ref()
        .map(|_| Arc::new(Metrics::default()));
    let mut scrapes = JoinSet::new();
    let listener = TcpListener::bind((address, config.port)).await?;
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
            Some(result) = scrapes.join_next(), if !scrapes.is_empty()=>{result?;}
            client = async {
                metrics_listener.as_ref().expect("metrics enabled").accept().await
            }, if metrics_listener.is_some() && scrapes.is_empty()=>{
                let (stream,_)=client?;
                let metrics = metrics.as_ref().expect("metrics enabled").clone();
                scrapes.spawn(async move {
                    let service=service_fn(move |req:hyper::Request<hyper::body::Incoming>| {
                        std::future::ready(Ok::<_,Infallible>(metrics.scrape(req.method(),req.uri().path())))
                    });
                    let conn=http_connection().serve_connection(TokioIo::new(stream),service);
                    let _=timeout(Duration::from_secs(5),conn).await;
                });
            }
            client = listener.accept(), if tasks.len()<config.max_connections=>{
                let (stream,_)=client?;
                let active = metrics.as_ref().map(Metrics::connection);
                tasks.spawn(async move {
                    let service=service_fn(|req:hyper::Request<hyper::body::Incoming>| {
                        let metrics = active.as_ref().map(|connection| &connection.0);
                        let count = !config.paths.contains(&req.uri().path());
                        async move {
                            let response = dispatch(req, config, health).await;
                            if count && let Some(metrics) = metrics {
                                metrics.record(response.status());
                            }
                            Ok::<_,Infallible>(response)
                        }
                    });
                    let conn=http_connection().serve_connection(TokioIo::new(stream),service);
                    let _=timeout(Duration::from_secs(5),conn).await;
                });
            }
        }
    }
    drop(listener);
    drop(metrics_listener);
    scrapes.shutdown().await;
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

fn pod_address(value: Option<&str>) -> io::Result<Ipv4Addr> {
    value
        .and_then(|s| s.parse::<Ipv4Addr>().ok())
        .filter(|ip| (1..=223).contains(&ip.octets()[0]) && !ip.is_loopback())
        .ok_or_else(|| io::ErrorKind::InvalidInput.into())
}

pub fn run(config: Config, health: Health) -> io::Result<()> {
    let status = std::fs::read_to_string("/proc/self/status")?;
    let uid = status
        .lines()
        .find_map(|s| s.strip_prefix("Uid:"))
        .and_then(|s| s.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u32>().ok());
    let Some(uid) = uid.filter(|id| *id != 0) else {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "non-root user required",
        ));
    };
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let address = match args.as_slice() {
        [] => Ipv4Addr::LOCALHOST,
        [flag] if flag == "--pod" && config.pod_ipv4 => {
            pod_address(std::env::var("AION_POD_IP").ok().as_deref())?
        }
        [flag, id] if flag == "--worker" && config.worker => {
            let quote = config.quote.ok_or(io::ErrorKind::InvalidInput)?;
            return worker::run(id.to_str().unwrap_or_default(), uid, quote);
        }
        _ => return Err(io::ErrorKind::InvalidInput.into()),
    };
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(serve(config, address, health))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pod_binding_requires_a_unicast_non_loopback_ipv4_address() {
        for invalid in [
            None,
            Some("bad"),
            Some("0.0.0.0"),
            Some("0.1.2.3"),
            Some("127.0.0.2"),
            Some("224.0.0.1"),
            Some("255.255.255.255"),
            Some("::1"),
        ] {
            assert!(pod_address(invalid).is_err());
        }
        assert_eq!(
            pod_address(Some("10.244.0.2")).unwrap(),
            Ipv4Addr::new(10, 244, 0, 2)
        );
    }
    #[test]
    fn cart_rejects_ambiguous_and_oversized_inputs() {
        let item = json!({"product_id":1,"quantity":2});
        for input in [
            r#"{"items":[{"product_id":1,"quantity":1,"quantity":2}]}"#.to_owned(),
            json!({"items":[[1,2]]}).to_string(),
            json!({"items":[item],"total_cents":null}).to_string(),
            json!({"items":[item],"reference":"é".repeat(65)}).to_string(),
            json!({"items":vec![item;101]}).to_string(),
        ] {
            assert_eq!(
                calculate(input.as_bytes(), |_, _, _| panic!()),
                Err((StatusCode::BAD_REQUEST, "invalid_cart"))
            );
        }
    }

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
