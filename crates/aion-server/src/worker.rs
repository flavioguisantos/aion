//! One local delivery per process. A committed receipt is the only durable effect.
use super::{BODY_LIMIT, Cart, Quote, cart_result, evaluate, parse_cart};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::Path,
};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    version: u8,
    id: String,
    request: Cart,
    total_cents: i32,
}

fn deliver(id: &str, uid: u32, quote: Quote) -> io::Result<Value> {
    if !(1..=64).contains(&id.len())
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
    {
        return Ok(json!({"error":"invalid_id"}));
    }
    let mut bytes = Vec::new();
    io::stdin()
        .take(BODY_LIMIT as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > BODY_LIMIT {
        return Ok(json!({"error":"body_too_large"}));
    }
    let request = match parse_cart(&bytes) {
        Ok(cart) => cart,
        Err((_, code)) => return Ok(json!({"error":code})),
    };

    // The operator owns the working directory. All local writers lock the same inode.
    let root = Path::new("receipts");
    let meta = root.symlink_metadata()?;
    if !meta.is_dir() || meta.uid() != uid || meta.mode() & 0o077 != 0 {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let directory = File::open(root)?;
    directory.lock()?;
    let path = root.join(format!("{id}.json"));
    let (event, receipt) = match path.symlink_metadata() {
        Ok(meta) => {
            if !meta.is_file() || meta.len() > 2 * BODY_LIMIT as u64 {
                return Err(io::ErrorKind::InvalidData.into());
            }
            let bytes = fs::read(&path)?;
            let saved: Receipt = serde_json::from_slice(&bytes)?;
            if saved.version != 1 || saved.id != id || serde_json::to_vec(&saved)? != bytes {
                return Err(io::ErrorKind::InvalidData.into());
            }
            if request != saved.request {
                return Ok(json!({"error":"id_conflict"}));
            }
            ("replayed", saved)
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let total = match evaluate(&request, quote) {
                Ok(value) => value,
                Err((_, code)) => return Ok(json!({"error":code})),
            };
            let receipt = Receipt {
                version: 1,
                id: id.to_owned(),
                request,
                total_cents: total,
            };
            publish(root, &path, &receipt)?;
            ("committed", receipt)
        }
        Err(e) => return Err(e),
    };
    directory.sync_all()?;
    Ok(json!({"event":event,"id":id,"result":cart_result(&receipt.request,receipt.total_cents)}))
}

fn publish(root: &Path, path: &Path, receipt: &Receipt) -> io::Result<()> {
    // Never overwrite an existing result, even if the process dies before acknowledgement.
    let pending = root.join(format!(
        ".pending-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(io::Error::other)?
            .as_nanos()
    ));
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(&pending)?;
    let result = (|| {
        serde_json::to_writer(&mut file, receipt)?;
        file.sync_all()?;
        fs::hard_link(&pending, path)
    })();
    fs::remove_file(pending)?;
    result
}

pub(super) fn run(id: &str, uid: u32, quote: Quote) -> io::Result<()> {
    let response = match deliver(id, uid, quote) {
        Ok(value) => value,
        Err(_) => {
            writeln!(io::stdout().lock(), "{}", json!({"error":"storage_or_io"}))?;
            std::process::exit(1);
        }
    };
    writeln!(io::stdout().lock(), "{response}")?;
    if response.get("error").is_some() {
        std::process::exit(2);
    }
    Ok(())
}
