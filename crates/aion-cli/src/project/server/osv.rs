//! Match the reviewed, stable Cargo releases against a trusted local OSV index.
use super::{Result, hash, invalid};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Read,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

const MAX_BYTES: u64 = 16 << 20;
const MAX_AGE: u64 = 7 * 86400;
type Version = [u64; 3];

fn stable(text: &str) -> Option<Version> {
    let mut parts = text.split('.');
    let mut result = [0; 3];
    for number in &mut result {
        let part = parts.next()?;
        if (part.len() > 1 && part.starts_with('0')) || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        *number = part.parse().ok()?;
    }
    parts.next().is_none().then_some(result)
}

fn affected(row: &Value, version: Version) -> Option<bool> {
    let versions = row["versions"].as_array()?;
    let ranges = row["ranges"].as_array()?;
    if versions.is_empty() && ranges.is_empty() {
        return None;
    }
    let mut hit = false;
    for exact in versions {
        let text = exact.as_str()?.split('+').next()?;
        hit |= stable(text)? == version;
    }
    for range in ranges {
        if range["type"] != "SEMVER" {
            return None;
        }
        let events = range["events"].as_array()?;
        if events.is_empty() {
            return None;
        }
        let mut start = None;
        for event in events {
            let fields = event.as_object()?;
            if fields.len() != 1 {
                return None;
            }
            let (kind, value) = fields.iter().next()?;
            let text = value.as_str()?;
            // A stable version is always above its own -0 prerelease boundary.
            let bound = if text == "0" && kind == "introduced" {
                [0; 3]
            } else {
                stable(text.strip_suffix("-0").unwrap_or(text))?
            };
            match kind.as_str() {
                "introduced" if start.is_none() => start = Some(bound),
                "fixed" | "last_affected" | "limit" => {
                    let lower = start.take()?;
                    if lower > bound {
                        return None;
                    }
                    let inclusive = kind == "last_affected" && !text.ends_with("-0");
                    hit |= lower <= version && (version < bound || (inclusive && version == bound));
                }
                _ => return None,
            }
        }
        hit |= start.is_some_and(|lower| lower <= version);
    }
    Some(hit)
}

fn compare(index: &Value, crates: &[Value], now: u64) -> Option<Value> {
    let latest = index["latest_modified"].as_u64()?;
    let archive = index["archive_sha256"].as_str()?;
    let records = index["records"].as_object()?;
    if index["format"] != "osv-crates-1"
        || records.is_empty()
        || index["count"].as_u64()? != records.len() as u64
        || now.checked_sub(latest)? > MAX_AGE
        || archive.len() != 64
        || !archive.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return None;
    }
    let mut locked = BTreeMap::new();
    for package in crates {
        let version = package["version"].as_str()?;
        locked.insert(
            package["name"].as_str()?,
            (version, stable(version.split('+').next()?)?),
        );
    }
    let mut matches = BTreeSet::new();
    for (id, rows) in records {
        if !(1..=128).contains(&id.len())
            || !id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        {
            return None;
        }
        let rows = rows.as_array()?;
        if rows.is_empty() {
            return None;
        }
        for row in rows {
            let name = row["name"].as_str()?;
            if let Some(&(version, number)) = locked.get(name)
                && affected(row, number)?
            {
                matches.insert((name, version, id));
            }
        }
    }
    let findings: Vec<_> = matches
        .into_iter()
        .map(|(name, version, id)| json!({"name":name,"version":version,"id":id}))
        .collect();
    Some(
        json!({"source":"OSV/crates.io","archive_sha256":archive,"latest_modified":latest,
        "advisories":records.len(),"checked":locked.len(),"findings":findings}),
    )
}

pub(super) fn scan(path: &Path, runtime: &Value) -> Result<Value> {
    let bad = || {
        invalid(
            "OSV",
            "E-AUDIT-002",
            "Use a trusted, complete crates.io index prepared from an OSV export updated within seven days",
        )
    };
    let meta = path.symlink_metadata().map_err(|_| bad())?;
    if !meta.is_file() || meta.len() > MAX_BYTES {
        return Err(bad());
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .and_then(|f| f.take(MAX_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|_| bad())?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(bad());
    }
    let index: Value = serde_json::from_slice(&bytes).map_err(|_| bad())?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| bad())?
        .as_secs();
    let mut report =
        compare(&index, runtime["crates"].as_array().ok_or_else(bad)?, now).ok_or_else(bad)?;
    report["index_sha256"] = json!(hash(&bytes));
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interval_boundaries_and_gaps() {
        let row = json!({"versions":["3.0.0"],"ranges":[{"type":"SEMVER","events":[
            {"introduced":"0"},{"fixed":"1.1.0"},{"introduced":"1.2.0-0"},{"last_affected":"1.3.0"},{"introduced":"4.0.0"}
        ]}]});
        for (version, expected) in [
            ("1.0.9", true),
            ("1.1.0", false),
            ("1.2.0", true),
            ("1.3.0", true),
            ("1.3.1", false),
            ("3.0.0", true),
            ("4.0.0", true),
        ] {
            assert_eq!(affected(&row, stable(version).unwrap()), Some(expected));
        }
        assert!(affected(&json!({"versions":[],"ranges":[{"type":"GIT"}]}), [1, 0, 0]).is_none());
    }
}
