use crate::Storage;
use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;

/// Reports used and total bytes for each configured mount. Unreachable mounts are skipped.
pub fn read(mounts: &[String]) -> Vec<Storage> {
    mounts.iter().filter_map(|mount| statvfs(mount)).collect()
}

#[cfg(unix)]
fn statvfs(mount: &str) -> Option<Storage> {
    let path = CString::new(std::path::Path::new(mount).as_os_str().as_bytes()).ok()?;
    let mut stats: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(path.as_ptr(), &mut stats) } != 0 {
        return None;
    }
    let fragment = stats.f_frsize as u64;
    let total_bytes = stats.f_blocks as u64 * fragment;
    let free_bytes = stats.f_bfree as u64 * fragment;
    Some(Storage {
        mount: mount.to_string(),
        total_bytes,
        used_bytes: total_bytes.saturating_sub(free_bytes),
    })
}

#[cfg(not(unix))]
fn statvfs(_mount: &str) -> Option<Storage> {
    None
}
