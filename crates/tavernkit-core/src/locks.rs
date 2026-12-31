use crate::merge::CoreError;
use chrono::Utc;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_yaml::Value as YamlValue;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LockKind {
    YamlKey,
    MdBlock,
    LineRange,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LockStatus {
    Locked,
    Unlocked,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LockEntry {
    pub id: String,
    pub file: String,
    pub kind: LockKind,
    pub selector: String,
    pub sha256: String,
    pub status: LockStatus,
    #[serde(default)]
    pub reason: String,
    #[serde(default)]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LockLedger {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub locks: Vec<LockEntry>,
}

fn default_version() -> u32 {
    1
}

impl Default for LockLedger {
    fn default() -> Self {
        Self {
            version: 1,
            locks: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LockViolation {
    pub id: String,
    pub file: String,
    pub selector: String,
    pub message: String,
}

pub fn ledger_path(project_dir: &Path) -> PathBuf {
    project_dir.join(".tavernkit").join("locks.yaml")
}

pub fn load_lock_ledger(project_dir: &Path) -> Result<LockLedger, CoreError> {
    let p = ledger_path(project_dir);
    if !p.exists() {
        return Ok(LockLedger::default());
    }
    let raw = fs::read_to_string(&p).map_err(|e| CoreError::Io(p.clone(), e))?;
    serde_yaml::from_str(&raw).map_err(|e| CoreError::Yaml(p, e))
}

pub fn save_lock_ledger(project_dir: &Path, ledger: &LockLedger) -> Result<PathBuf, CoreError> {
    let p = ledger_path(project_dir);
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).map_err(|e| CoreError::Io(parent.to_path_buf(), e))?;
    }
    let body = serde_yaml::to_string(ledger).map_err(|e| CoreError::Yaml(p.clone(), e))?;
    fs::write(&p, body).map_err(|e| CoreError::Io(p.clone(), e))?;
    Ok(p)
}

fn sha256_hex(s: &str) -> String {
    let mut h = Sha256::new();
    h.update(s.as_bytes());
    format!("{:x}", h.finalize())
}

fn extract_yaml_key_hash(raw: &str, selector: &str, file_hint: &Path) -> Result<String, CoreError> {
    let root: YamlValue =
        serde_yaml::from_str(raw).map_err(|e| CoreError::Yaml(file_hint.to_path_buf(), e))?;
    let mut cur = &root;
    for seg in selector.split('.').filter(|s| !s.is_empty()) {
        match cur {
            YamlValue::Mapping(m) => {
                cur = m.get(YamlValue::String(seg.to_string())).ok_or_else(|| {
                    CoreError::InvalidProject(format!(
                        "YAML key path '{}' missing segment '{}' in {}",
                        selector,
                        seg,
                        file_hint.display()
                    ))
                })?;
            }
            _ => {
                return Err(CoreError::InvalidProject(format!(
                    "YAML key path '{}' hit non-mapping at '{}' in {}",
                    selector,
                    seg,
                    file_hint.display()
                )));
            }
        }
    }
    let canonical =
        serde_yaml::to_string(cur).map_err(|e| CoreError::Yaml(file_hint.to_path_buf(), e))?;
    Ok(sha256_hex(canonical.trim()))
}

fn extract_md_block_hash(raw: &str, block_id: &str, file_hint: &Path) -> Result<String, CoreError> {
    let esc = regex::escape(block_id);
    let pat = format!(
        r"(?s)(?:#\s*@lock:start\(id={esc}\)|<!--\s*@lock:start\(id={esc}\)\s*-->)\r?\n(.*?)\r?\n(?:#\s*@lock:end|<!--\s*@lock:end\s*-->)"
    );
    let re = Regex::new(&pat).map_err(|e| CoreError::InvalidProject(e.to_string()))?;
    let cap = re.captures(raw).ok_or_else(|| {
        CoreError::InvalidProject(format!(
            "Markdown lock block '{}' not found in {}",
            block_id,
            file_hint.display()
        ))
    })?;
    let norm = cap[1]
        .lines()
        .map(|l| l.trim_end())
        .collect::<Vec<_>>()
        .join("\n");
    Ok(sha256_hex(&norm))
}

fn extract_line_range_hash(raw: &str, range: &str, file_hint: &Path) -> Result<String, CoreError> {
    let parts: Vec<&str> = range.split('-').collect();
    let (start, end): (usize, usize) = match parts.as_slice() {
        [single] => {
            let n = single.trim().parse().map_err(|_| {
                CoreError::InvalidProject(format!("Invalid line selector '{range}'"))
            })?;
            (n, n)
        }
        [a, b] => (
            a.trim().parse().map_err(|_| {
                CoreError::InvalidProject(format!("Invalid line start in '{range}'"))
            })?,
            b.trim().parse().map_err(|_| {
                CoreError::InvalidProject(format!("Invalid line end in '{range}'"))
            })?,
        ),
        _ => {
            return Err(CoreError::InvalidProject(format!(
                "Invalid line range '{range}'"
            )));
        }
    };
    if start == 0 || end < start {
        return Err(CoreError::InvalidProject(format!(
            "Invalid 1-based line range '{range}'"
        )));
    }
    let lines: Vec<&str> = raw.lines().collect();
    if end > lines.len() {
        return Err(CoreError::InvalidProject(format!(
            "Line range '{range}' exceeds file length ({}) in {}",
            lines.len(),
            file_hint.display()
        )));
    }
    let slice = lines[start - 1..end]
        .iter()
        .map(|l| l.trim_end())
        .collect::<Vec<_>>()
        .join("\n");
    Ok(sha256_hex(&slice))
}

pub fn compute_content_hash(
    raw: &str,
    kind: &LockKind,
    selector: &str,
    file_hint: &Path,
) -> Result<String, CoreError> {
    match kind {
        LockKind::YamlKey => extract_yaml_key_hash(raw, selector, file_hint),
        LockKind::MdBlock => extract_md_block_hash(raw, selector, file_hint),
        LockKind::LineRange => extract_line_range_hash(raw, selector, file_hint),
    }
}

pub fn lock_target(
    project_dir: &Path,
    id: &str,
    rel_file: &str,
    kind: LockKind,
    selector: &str,
    reason: &str,
) -> Result<LockEntry, CoreError> {
    let norm_file = rel_file.replace('\\', "/");
    let full_path = project_dir.join(&norm_file);
    let raw = fs::read_to_string(&full_path).map_err(|e| CoreError::Io(full_path.clone(), e))?;
    let sha = compute_content_hash(&raw, &kind, selector, &full_path)?;
    let mut ledger = load_lock_ledger(project_dir)?;
    let entry = LockEntry {
        id: id.to_string(),
        file: norm_file,
        kind,
        selector: selector.to_string(),
        sha256: sha,
        status: LockStatus::Locked,
        reason: reason.to_string(),
        updated_at: Utc::now().to_rfc3339(),
    };
    if let Some(pos) = ledger.locks.iter().position(|e| e.id == id) {
        ledger.locks[pos] = entry.clone();
    } else {
        ledger.locks.push(entry.clone());
    }
    save_lock_ledger(project_dir, &ledger)?;
    Ok(entry)
}

pub fn unlock_target(
    project_dir: &Path,
    id: &str,
    reason: &str,
) -> Result<LockEntry, CoreError> {
    let mut ledger = load_lock_ledger(project_dir)?;
    let entry = ledger
        .locks
        .iter_mut()
        .find(|e| e.id == id)
        .ok_or_else(|| CoreError::InvalidProject(format!("Lock id '{id}' not found")))?;
    entry.status = LockStatus::Unlocked;
    if !reason.trim().is_empty() {
        entry.reason = reason.to_string();
    }
    entry.updated_at = Utc::now().to_rfc3339();
    let cloned = entry.clone();
    save_lock_ledger(project_dir, &ledger)?;
    Ok(cloned)
}

pub fn consume_unlock_requests(
    project_dir: &Path,
    requests_file: Option<&Path>,
) -> Result<Vec<String>, CoreError> {
    let path = requests_file
        .map(PathBuf::from)
        .unwrap_or_else(|| project_dir.join("UNLOCK_REQUESTS.md"));
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(&path).map_err(|e| CoreError::Io(path.clone(), e))?;
    let re = Regex::new(r"^(\s*-\s*\[[xX]\]\s*)unlock:\s*([A-Za-z0-9_.\-]+)(.*)$").unwrap();
    let mut unlocked = Vec::new();
    let mut out_lines = Vec::new();
    for line in raw.lines() {
        if let Some(cap) = re.captures(line) {
            let id = cap[2].trim().to_string();
            let rest = cap[3].trim();
            if unlock_target(project_dir, &id, rest).is_ok() {
                unlocked.push(id.clone());
                out_lines.push(format!("{}[CONSUMED] unlock: {}{}", &cap[1], id, &cap[3]));
                continue;
            }
        }
        out_lines.push(line.to_string());
    }
    if !unlocked.is_empty() {
        let mut updated = out_lines.join("\n");
        updated.push('\n');
        fs::write(&path, updated).map_err(|e| CoreError::Io(path, e))?;
    }
    Ok(unlocked)
}

pub fn verify_locks(project_dir: &Path) -> Result<Vec<LockViolation>, CoreError> {
    let ledger = load_lock_ledger(project_dir)?;
    let mut violations = Vec::new();
    for entry in &ledger.locks {
        if entry.status != LockStatus::Locked {
            continue;
        }
        let full = project_dir.join(&entry.file);
        let raw = match fs::read_to_string(&full) {
            Ok(s) => s,
            Err(_) => {
                violations.push(LockViolation {
                    id: entry.id.clone(),
                    file: entry.file.clone(),
                    selector: entry.selector.clone(),
                    message: "Locked file is missing or unreadable".into(),
                });
                continue;
            }
        };
        match compute_content_hash(&raw, &entry.kind, &entry.selector, &full) {
            Ok(actual) if actual == entry.sha256 => {}
            Ok(_) => violations.push(LockViolation {
                id: entry.id.clone(),
                file: entry.file.clone(),
                selector: entry.selector.clone(),
                message: format!(
                    "Locked target modified without unlock (run `tavernkit unlock {} --reason ...` first)",
                    entry.id
                ),
            }),
            Err(e) => violations.push(LockViolation {
                id: entry.id.clone(),
                file: entry.file.clone(),
                selector: entry.selector.clone(),
                message: format!("Locked target missing/corrupted: {e}"),
            }),
        }
    }
    Ok(violations)
}

pub fn verify_pending_file_write(
    project_dir: &Path,
    rel_file: &str,
    new_content: &str,
) -> Result<(), CoreError> {
    let ledger = load_lock_ledger(project_dir)?;
    let norm = rel_file.replace('\\', "/");
    let hint = project_dir.join(&norm);
    for entry in &ledger.locks {
        if entry.status != LockStatus::Locked || entry.file != norm {
            continue;
        }
        let actual = compute_content_hash(new_content, &entry.kind, &entry.selector, &hint)?;
        if actual != entry.sha256 {
            return Err(CoreError::InvalidProject(format!(
                "Write blocked by active lock '{}' on {} ({}): run `tavernkit unlock {}` first",
                entry.id, entry.file, entry.selector, entry.id
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_yaml_key_and_md_block_lock_lifecycle() {
        let dir = tempdir().unwrap();
        let yaml_path = dir.path().join("base.yaml");
        fs::write(&yaml_path, "角色标识:\n  全名: 示例角色甲\n  备注: 可改\n").unwrap();
        let md_path = dir.path().join("notes.md");
        fs::write(
            &md_path,
            "# Notes\n<!-- @lock:start(id=canon_p1) -->\n原作第1话固定事实\n<!-- @lock:end -->\n自由区\n",
        )
        .unwrap();

        lock_target(dir.path(), "L-yaml", "base.yaml", LockKind::YamlKey, "角色标识.全名", "canon").unwrap();
        lock_target(dir.path(), "L-md", "notes.md", LockKind::MdBlock, "canon_p1", "canon").unwrap();
        assert!(verify_locks(dir.path()).unwrap().is_empty());

        // Editing unlocked field passes
        fs::write(&yaml_path, "角色标识:\n  全名: 示例角色甲\n  备注: 已改\n").unwrap();
        assert!(verify_locks(dir.path()).unwrap().is_empty());

        // Editing locked field fails
        fs::write(&yaml_path, "角色标识:\n  全名: 误改\n  备注: 已改\n").unwrap();
        assert_eq!(verify_locks(dir.path()).unwrap().len(), 1);

        // Mobile UNLOCK_REQUESTS.md consumption unlocks cleanly
        fs::write(dir.path().join("UNLOCK_REQUESTS.md"), "- [x] unlock: L-yaml 修正名称\n").unwrap();
        let consumed = consume_unlock_requests(dir.path(), None).unwrap();
        assert_eq!(consumed, vec!["L-yaml"]);
        assert!(verify_locks(dir.path()).unwrap().is_empty());
    }
}
