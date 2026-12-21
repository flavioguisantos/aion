//! Capture only the authorized projections before accepting MCP requests.
//! The MCP session receives neither the roots nor the raw documents.
use crate::{project, workflow::state};
use serde_json::Value;
#[cfg(any(target_os = "linux", windows))]
use std::{fs::File, io::Read};

#[derive(Default)]
pub(super) struct Snapshots {
    pub(super) project: Option<Value>,
    pub(super) workflow: Option<Value>,
}

impl Snapshots {
    pub(super) fn load(
        workspace: Option<&str>,
        workflow: Option<&str>,
    ) -> Result<Self, &'static str> {
        let mut snapshots = Self::default();
        if let Some(root) = workspace {
            let error = "Cannot inspect workspace. Check the absolute directory and aion.toml";
            let raw = read(root, "aion.toml", project::MANIFEST_LIMIT).ok_or(error)?;
            snapshots.project =
                Some(project::manifest_summary(&raw.replace("\r\n", "\n")).ok_or(error)?);
        }
        if let Some(root) = workflow {
            let error = "Cannot inspect workflow. Check the absolute directory and workflow.json";
            let raw = read(root, "workflow.json", state::MAX_BYTES as u64).ok_or(error)?;
            // Replay compares the original bytes, including the single final LF.
            snapshots.workflow = Some(state::report_from_bytes(raw.as_bytes()).ok_or(error)?);
        }
        Ok(snapshots)
    }
}

fn read(root: &str, name: &'static str, limit: u64) -> Option<String> {
    if root.len() > 4096 || root.chars().any(char::is_control) {
        return None;
    }
    read_file(root, name, limit)
}

#[cfg(any(target_os = "linux", windows))]
fn components(path: &str) -> Option<Vec<&str>> {
    let parts: Vec<_> = path.trim_end_matches('/').split('/').collect();
    if parts.len() > 64 || parts.iter().any(|p| matches!(*p, "" | "." | "..")) {
        return None;
    }
    Some(parts)
}

#[cfg(any(target_os = "linux", windows))]
fn read_pinned(file: &File, limit: u64) -> Option<String> {
    let before = file.metadata().ok()?;
    if !before.is_file() || !(1..=limit).contains(&before.len()) {
        return None;
    }
    let mut data = String::new();
    file.take(limit + 1).read_to_string(&mut data).ok()?;
    let after = file.metadata().ok()?;
    if before.len() != data.len() as u64
        || before.len() != after.len()
        || before.modified().ok()? != after.modified().ok()?
    {
        return None;
    }
    Some(data)
}

#[cfg(target_os = "linux")]
fn read_file(root: &str, name: &str, limit: u64) -> Option<String> {
    use libc::{O_DIRECTORY, O_NOFOLLOW, O_NONBLOCK, O_PATH};
    use std::os::{
        fd::AsRawFd,
        unix::fs::{MetadataExt, OpenOptionsExt},
    };

    // Resolve exactly one component at a time relative to a pinned directory.
    // O_PATH lets us reject non-regular objects before opening them for I/O.
    let parts = components(root.strip_prefix('/')?)?;
    let fd_path = |f: &File| format!("/proc/self/fd/{}", f.as_raw_fd());
    let mut directory = File::options();
    directory
        .read(true)
        .custom_flags(O_PATH | O_NOFOLLOW | O_DIRECTORY);
    let mut dir = directory.open("/").ok()?;
    for part in parts {
        dir = directory.open(format!("{}/{part}", fd_path(&dir))).ok()?;
    }
    let pinned = File::options()
        .read(true)
        .custom_flags(O_PATH | O_NOFOLLOW)
        .open(format!("{}/{name}", fd_path(&dir)))
        .ok()?;
    let meta = pinned.metadata().ok()?;
    if !meta.is_file() || meta.nlink() != 1 || meta.dev() != dir.metadata().ok()?.dev() {
        return None;
    }
    let file = File::options()
        .read(true)
        .custom_flags(O_NONBLOCK)
        .open(fd_path(&pinned))
        .ok()?;
    let data = read_pinned(&file, limit)?;
    let after = file.metadata().ok()?;
    (after.nlink() == 1 && (meta.ctime(), meta.ctime_nsec()) == (after.ctime(), after.ctime_nsec()))
        .then_some(data)
}

#[cfg(windows)]
fn read_file(root: &str, name: &str, limit: u64) -> Option<String> {
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
    use winapi_util::file::{information, typ};
    use windows_sys::Win32::Storage::FileSystem::*;

    let root = root.replace('\\', "/");
    if !matches!(root.as_bytes(), [drive, b':', b'/', ..] if drive.is_ascii_alphabetic()) {
        return None;
    }
    let parts = components(&root[3..])?;
    if parts
        .iter()
        .any(|p| p.ends_with(['.', ' ']) || p.contains([':', '*', '?', '"', '<', '>', '|']))
    {
        return None;
    }
    // Only construct verbatim paths from a drive root and literal components,
    // so Windows cannot reinterpret a directory name as a DOS device.
    let mut path = format!(r"\\?\{}", &root[..2]);
    let flags = FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_OPEN_NO_RECALL;
    let ordinary = |file: &File| -> Option<bool> {
        let attributes = file.metadata().ok()?.file_attributes();
        let denied = FILE_ATTRIBUTE_REPARSE_POINT
            | FILE_ATTRIBUTE_DEVICE
            | FILE_ATTRIBUTE_OFFLINE
            | FILE_ATTRIBUTE_RECALL_ON_OPEN
            | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS;
        Some(attributes & denied == 0 && typ(file).ok()?.is_disk())
    };
    // Hold every parent without write/delete sharing until the file is read.
    let mut parents = Vec::new();
    for part in parts {
        path.push('\\');
        path.push_str(part);
        let dir = File::options()
            .access_mode(FILE_READ_ATTRIBUTES)
            .share_mode(FILE_SHARE_READ)
            .custom_flags(flags | FILE_FLAG_BACKUP_SEMANTICS)
            .open(&path)
            .ok()?;
        if !ordinary(&dir)? || !dir.metadata().ok()?.is_dir() {
            return None;
        }
        parents.push(dir);
    }
    let file = File::options()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(flags)
        .open(format!(r"{path}\{name}"))
        .ok()?;
    if !ordinary(&file)? || information(&file).ok()?.number_of_links() != 1 {
        return None;
    }
    let data = read_pinned(&file, limit)?;
    (information(&file).ok()?.number_of_links() == 1).then_some(data)
}

#[cfg(not(any(target_os = "linux", windows)))]
fn read_file(_: &str, _: &str, _: u64) -> Option<String> {
    None
}
