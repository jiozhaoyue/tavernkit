use crate::sqlite::StoreError;
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchiveResult {
    pub remote: String,
    pub backup_dir: String,
    pub dry_run: bool,
    pub stdout: String,
}

/// Non-destructive one-way archive mirror to Google Drive / OneDrive.
/// Uses `rclone copy --backup-dir` (NEVER `rclone bisync`, NEVER silent delete).
pub fn archive_one_way(src_dir: &Path, remote_root: &str, dry_run: bool) -> Result<ArchiveResult, StoreError> {
    let ts = Local::now().format("%Y-%m-%d_%H%M%S").to_string();
    let trimmed = remote_root.trim_end_matches('/');
    let backup_dir = format!("{trimmed}/_history/{ts}");

    let mut cmd = Command::new("rclone");
    cmd.arg("copy")
        .arg(src_dir)
        .arg(trimmed)
        .arg("--backup-dir")
        .arg(&backup_dir)
        .arg("--exclude")
        .arg(".git/**")
        .arg("--exclude")
        .arg(".runtime/**")
        .arg("--exclude")
        .arg("node_modules/**")
        .arg("--exclude")
        .arg("target/**")
        .arg("--exclude")
        .arg("__pycache__/**")
        .arg("--drive-skip-gdocs")
        .arg("--transfers")
        .arg("8");

    if dry_run {
        cmd.arg("--dry-run");
    }

    let out = cmd.output().map_err(|e| StoreError::Cmd(e.to_string()))?;
    if !out.status.success() {
        return Err(StoreError::Cmd(format!(
            "rclone copy failed: {}",
            String::from_utf8_lossy(&out.stderr)
        )));
    }

    Ok(ArchiveResult {
        remote: trimmed.to_string(),
        backup_dir,
        dry_run,
        stdout: String::from_utf8_lossy(&out.stdout).to_string(),
    })
}
