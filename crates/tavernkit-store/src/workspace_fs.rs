use crate::skills::SkillSourceConfig;
use crate::sqlite::StoreError;
use chrono::Local;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

const MAX_READ_BYTES: u64 = 4 * 1024 * 1024;
const SKIP_DIRS: &[&str] = &[
    ".git",
    ".runtime",
    "node_modules",
    "target",
    "__pycache__",
    ".history",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceNode {
    pub id: String,
    pub path: String,
    #[serde(default)]
    pub project_subpath: Option<String>,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub rating: Option<String>,
    #[serde(default)]
    pub git: Option<bool>,
    #[serde(default)]
    pub remote: Option<String>,
    #[serde(default)]
    pub depends_on: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceManifest {
    #[serde(default)]
    pub workspace: String,
    #[serde(default)]
    pub derived_root: Option<String>,
    #[serde(default)]
    pub assets_root: Option<String>,
    #[serde(default)]
    pub nodes: Vec<WorkspaceNode>,
    #[serde(default)]
    pub skills_sources: Vec<SkillSourceConfig>,
    #[serde(default)]
    pub archive_remotes: BTreeMap<String, serde_yaml::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeNode {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub readonly: bool,
    pub write_state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<Vec<TreeNode>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileContent {
    pub path: String,
    pub content: String,
    pub size: usize,
    pub sha256: String,
    pub readonly: bool,
    pub write_state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileWriteResult {
    pub path: String,
    pub size: usize,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoftDeleteResult {
    pub path: String,
    pub trashed_to: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitRepoStatus {
    pub name: String,
    pub path: String,
    pub branch: String,
    pub head: String,
    pub dirty_count: usize,
    pub dirty_files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitWorkspaceStatus {
    pub root: GitRepoStatus,
    pub submodules: Vec<GitRepoStatus>,
}

pub fn list_workspace_manifest(ws_root: &Path) -> Result<WorkspaceManifest, StoreError> {
    let f = ws_root.join("workspace.yaml");
    if !f.is_file() {
        return Ok(WorkspaceManifest {
            workspace: ws_root
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("workspace")
                .to_string(),
            derived_root: None,
            assets_root: None,
            nodes: vec![],
            skills_sources: vec![],
            archive_remotes: BTreeMap::new(),
        });
    }
    let raw = fs::read_to_string(&f)?;
    Ok(serde_yaml::from_str(&raw)?)
}

fn is_sensitive_segment(seg: &str) -> bool {
    let low = seg.to_ascii_lowercase();
    if matches!(
        low.as_str(),
        ".git" | ".env" | "worker.env" | ".npmrc" | ".netrc" | "id_rsa" | "id_ed25519" | "credentials"
    ) {
        return true;
    }
    low.starts_with(".env.")
        || low.starts_with("credentials.")
        || low.starts_with("secrets.")
        || low.starts_with("id_rsa.")
        || low.starts_with("id_ed25519.")
        || low.ends_with(".key")
        || low.ends_with(".pem")
        || low.ends_with(".p12")
        || low.ends_with(".pfx")
}

/// Validate and normalize a workspace-relative path, rejecting traversal and sensitive files.
pub fn normalize_rel_path(rel: &str) -> Result<PathBuf, StoreError> {
    if rel.contains('\0') {
        return Err(StoreError::Forbidden("NUL byte in path is forbidden".into()));
    }
    let trimmed = rel.trim().trim_start_matches('/');
    if Path::new(rel.trim()).is_absolute() {
        return Err(StoreError::Forbidden(format!(
            "absolute path forbidden: {rel}"
        )));
    }
    let p = Path::new(trimmed);
    let mut clean = PathBuf::new();
    for comp in p.components() {
        match comp {
            Component::Normal(seg) => {
                let s = seg.to_string_lossy();
                if is_sensitive_segment(&s) {
                    return Err(StoreError::Forbidden(format!(
                        "access to sensitive path segment '{s}' is forbidden"
                    )));
                }
                clean.push(seg);
            }
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(StoreError::Forbidden(format!(
                    "path traversal forbidden: {rel}"
                )));
            }
        }
    }
    Ok(clean)
}

pub fn is_readonly_rel(rel: &Path) -> bool {
    let segs: Vec<String> = rel
        .components()
        .filter_map(|c| match c {
            Component::Normal(s) => Some(s.to_string_lossy().to_ascii_lowercase()),
            _ => None,
        })
        .collect();
    if segs.iter().any(|s| s == "originals") {
        return true;
    }
    // Protect lock ledgers from direct overwrite/delete via generic file API.
    if segs.windows(2).any(|w| w[0] == ".tavernkit" && w[1] == "locks.yaml") {
        return true;
    }
    false
}

/// Resolve a relative path against `ws_root`, canonicalizing the deepest existing ancestor
/// so newly created files cannot escape via a parent-directory symlink.
pub fn resolve_checked(ws_root: &Path, rel: &str) -> Result<(PathBuf, PathBuf), StoreError> {
    let clean_rel = normalize_rel_path(rel)?;
    let root_canon = fs::canonicalize(ws_root)?;
    let target = root_canon.join(&clean_rel);

    // Reject dangling symlinks at target or intermediate segments pointing outside root.
    let mut probe = root_canon.clone();
    for comp in clean_rel.components() {
        if let Component::Normal(seg) = comp {
            probe.push(seg);
            if let Ok(meta) = fs::symlink_metadata(&probe) {
                if meta.file_type().is_symlink() {
                    match fs::canonicalize(&probe) {
                        Ok(canon) if canon.starts_with(&root_canon) => {}
                        _ => {
                            return Err(StoreError::Forbidden(
                                "symlink escapes workspace root".into(),
                            ));
                        }
                    }
                }
            }
        }
    }

    // Walk upward to the deepest existing ancestor and verify it stays inside root_canon.
    let mut anc = target.as_path();
    while !anc.exists() {
        match anc.parent() {
            Some(p) => anc = p,
            None => break,
        }
    }
    if anc.exists() {
        let anc_canon = fs::canonicalize(anc)?;
        if !anc_canon.starts_with(&root_canon) {
            return Err(StoreError::Forbidden(
                "symlink escapes workspace root".into(),
            ));
        }
    }
    Ok((clean_rel, target))
}

fn find_enclosing_lock_project<'a>(root_canon: &Path, target: &'a Path) -> Option<&'a Path> {
    let mut cur = target.parent()?;
    while cur.starts_with(root_canon) {
        if cur.join(".tavernkit").join("locks.yaml").is_file() {
            return Some(cur);
        }
        if cur == root_canon {
            break;
        }
        cur = cur.parent()?;
    }
    None
}

fn has_active_file_lock(root_canon: &Path, target: &Path) -> Result<Option<String>, StoreError> {
    let Some(proj_dir) = find_enclosing_lock_project(root_canon, target) else {
        return Ok(None);
    };
    let rel = target
        .strip_prefix(proj_dir)
        .map_err(|_| StoreError::Forbidden("target escapes lock project root".into()))?
        .to_string_lossy()
        .replace('\\', "/");
    let ledger = tavernkit_core::load_lock_ledger(proj_dir).map_err(|e| {
        StoreError::Forbidden(format!(
            "lock ledger unreadable (fail-closed): {e}"
        ))
    })?;
    Ok(ledger
        .locks
        .into_iter()
        .find(|e| e.status == tavernkit_core::LockStatus::Locked && e.file == rel)
        .map(|e| e.id))
}

fn canonical_inside_root(root_canon: &Path, target: &Path) -> Result<(PathBuf, PathBuf), StoreError> {
    if !target.exists() {
        let rel = target
            .strip_prefix(root_canon)
            .map_err(|_| StoreError::Forbidden("target escapes workspace root".into()))?
            .to_path_buf();
        return Ok((rel, target.to_path_buf()));
    }
    let canon = fs::canonicalize(target)?;
    if !canon.starts_with(root_canon) {
        return Err(StoreError::Forbidden("symlink escapes workspace root".into()));
    }
    let rel = canon
        .strip_prefix(root_canon)
        .map_err(|_| StoreError::Forbidden("target escapes workspace root".into()))?
        .to_path_buf();
    Ok((rel, canon))
}

fn find_protected_descendant(root_canon: &Path, dir: &Path) -> Result<Option<String>, StoreError> {
    let entries = fs::read_dir(dir)?;
    for entry in entries {
        let entry = entry?;
        let p = entry.path();
        let meta = fs::symlink_metadata(&p)?;
        let (rel, eff) = if meta.file_type().is_symlink() {
            match fs::canonicalize(&p) {
                Ok(c) if c.starts_with(root_canon) => {
                    let r = c.strip_prefix(root_canon).unwrap_or(c.as_path()).to_path_buf();
                    (r, c)
                }
                _ => continue,
            }
        } else {
            let r = p.strip_prefix(root_canon).unwrap_or(p.as_path()).to_path_buf();
            (r, p.clone())
        };
        if is_readonly_rel(&rel) {
            return Ok(Some(format!("contains protected path '{}'", rel.display())));
        }
        if meta.file_type().is_dir() {
            if let Some(reason) = find_protected_descendant(root_canon, &eff)? {
                return Ok(Some(reason));
            }
        } else if let Some(lock_id) = has_active_file_lock(root_canon, &eff)? {
            return Ok(Some(format!(
                "contains actively locked file '{}' (lock '{lock_id}')",
                rel.display()
            )));
        }
    }
    Ok(None)
}

fn write_state_label(ws_root: &Path, clean_rel: &Path, target: &Path) -> String {
    if is_readonly_rel(clean_rel) {
        return "protected".into();
    }
    if let Ok(root_canon) = fs::canonicalize(ws_root) {
        if let Ok((canon_rel, canon_target)) = canonical_inside_root(&root_canon, target) {
            if is_readonly_rel(&canon_rel) {
                return "protected".into();
            }
            match has_active_file_lock(&root_canon, &canon_target) {
                Ok(Some(lock_id)) => return format!("locked:{lock_id}"),
                Err(_) => return "protected:lock_ledger_error".into(),
                Ok(None) => {}
            }
        }
    }
    "editable".into()
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    format!("{:x}", h.finalize())
}

fn build_tree_node(ws_root: &Path, dir: &Path, rel_prefix: &Path, depth: usize) -> Vec<TreeNode> {
    if depth == 0 {
        return vec![];
    }
    let mut entries: Vec<_> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .collect();
    entries.sort_by_key(|e| {
        let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
        (!is_dir, e.file_name().to_string_lossy().to_lowercase())
    });

    let mut nodes = Vec::new();
    for e in entries {
        let name = e.file_name().to_string_lossy().to_string();
        if SKIP_DIRS.contains(&name.as_str()) || is_sensitive_segment(&name) {
            continue;
        }
        let path = e.path();
        let rel = if rel_prefix.as_os_str().is_empty() {
            PathBuf::from(&name)
        } else {
            rel_prefix.join(&name)
        };
        let meta = match e.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        let is_dir = meta.is_dir();
        let readonly = is_readonly_rel(&rel);
        let write_state = if readonly {
            "protected".to_string()
        } else if is_dir {
            "editable".to_string()
        } else {
            write_state_label(ws_root, &rel, &path)
        };
        let children = if is_dir && depth > 1 {
            Some(build_tree_node(ws_root, &path, &rel, depth - 1))
        } else if is_dir {
            Some(vec![])
        } else {
            None
        };
        nodes.push(TreeNode {
            name,
            path: rel.to_string_lossy().replace('\\', "/"),
            is_dir,
            size: if is_dir { 0 } else { meta.len() },
            readonly,
            write_state,
            children,
        });
    }
    nodes
}

pub fn list_tree(ws_root: &Path, rel: &str, max_depth: usize) -> Result<Vec<TreeNode>, StoreError> {
    let (clean_rel, target) = resolve_checked(ws_root, rel)?;
    if !target.is_dir() {
        return Err(StoreError::NotFound(format!("directory not found: {rel}")));
    }
    let depth = max_depth.clamp(1, 8);
    Ok(build_tree_node(ws_root, &target, &clean_rel, depth))
}

pub fn read_file(ws_root: &Path, rel: &str) -> Result<FileContent, StoreError> {
    let (clean_rel, target) = resolve_checked(ws_root, rel)?;
    if !target.is_file() {
        return Err(StoreError::NotFound(format!("file not found: {rel}")));
    }
    let meta = fs::metadata(&target)?;
    if meta.len() > MAX_READ_BYTES {
        return Err(StoreError::Forbidden(format!(
            "file exceeds 4 MiB text read limit ({} bytes)",
            meta.len()
        )));
    }
    let bytes = fs::read(&target)?;
    let content = String::from_utf8(bytes.clone())
        .map_err(|_| StoreError::Forbidden("binary file cannot be read as UTF-8 text".into()))?;
    let readonly = is_readonly_rel(&clean_rel);
    let write_state = write_state_label(ws_root, &clean_rel, &target);
    Ok(FileContent {
        path: clean_rel.to_string_lossy().replace('\\', "/"),
        size: bytes.len(),
        sha256: sha256_hex(&bytes),
        readonly,
        write_state,
        content,
    })
}

pub fn write_file(
    ws_root: &Path,
    rel: &str,
    content: &str,
    expected_sha256: Option<&str>,
) -> Result<FileWriteResult, StoreError> {
    let (clean_rel, target) = resolve_checked(ws_root, rel)?;
    if clean_rel.as_os_str().is_empty() {
        return Err(StoreError::Forbidden("empty file path".into()));
    }
    if is_readonly_rel(&clean_rel) {
        return Err(StoreError::Forbidden(format!(
            "protected path is read-only: {}",
            clean_rel.display()
        )));
    }
    let root_canon = fs::canonicalize(ws_root)?;
    let (canon_rel, canon_target) = canonical_inside_root(&root_canon, &target)?;
    if is_readonly_rel(&canon_rel) {
        return Err(StoreError::Forbidden(format!(
            "protected path is read-only: {}",
            canon_rel.display()
        )));
    }
    if let Some(proj_dir) = find_enclosing_lock_project(&root_canon, &canon_target) {
        if let Ok(rel_proj) = canon_target.strip_prefix(proj_dir) {
            let rel_proj_str = rel_proj.to_string_lossy().replace('\\', "/");
            tavernkit_core::locks::verify_pending_file_write(proj_dir, &rel_proj_str, content)
                .map_err(|e| StoreError::Forbidden(format!("locked: {e}")))?;
        }
    }
    if let Some(exp) = expected_sha256 {
        if target.is_file() {
            let cur = fs::read(&target)?;
            let cur_sha = sha256_hex(&cur);
            if !cur_sha.eq_ignore_ascii_case(exp.trim()) {
                return Err(StoreError::Conflict(format!(
                    "sha256 mismatch: expected={exp} current={cur_sha}"
                )));
            }
        }
    }
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = target.with_extension(format!(
        "tk_tmp_{}_{}",
        std::process::id(),
        Local::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    fs::write(&tmp, content.as_bytes())?;
    if let Err(e) = fs::rename(&tmp, &target) {
        let _ = fs::remove_file(&tmp);
        return Err(StoreError::Io(e));
    }
    Ok(FileWriteResult {
        path: clean_rel.to_string_lossy().replace('\\', "/"),
        size: content.len(),
        sha256: sha256_hex(content.as_bytes()),
    })
}

pub fn mkdir_in_workspace(ws_root: &Path, rel: &str) -> Result<String, StoreError> {
    let (clean_rel, target) = resolve_checked(ws_root, rel)?;
    if clean_rel.as_os_str().is_empty() || is_readonly_rel(&clean_rel) {
        return Err(StoreError::Forbidden(format!(
            "cannot mkdir at {}",
            clean_rel.display()
        )));
    }
    fs::create_dir_all(&target)?;
    Ok(clean_rel.to_string_lossy().replace('\\', "/"))
}

pub fn soft_delete_file(ws_root: &Path, rel: &str) -> Result<SoftDeleteResult, StoreError> {
    let (clean_rel, target) = resolve_checked(ws_root, rel)?;
    if clean_rel.as_os_str().is_empty() {
        return Err(StoreError::Forbidden("cannot delete workspace root".into()));
    }
    if is_readonly_rel(&clean_rel) {
        return Err(StoreError::Forbidden(format!(
            "protected path is read-only: {}",
            clean_rel.display()
        )));
    }
    let root_canon = fs::canonicalize(ws_root)?;
    if !target.exists() {
        return Err(StoreError::NotFound(format!("not found: {rel}")));
    }
    let (canon_rel, canon_target) = canonical_inside_root(&root_canon, &target)?;
    if is_readonly_rel(&canon_rel) {
        return Err(StoreError::Forbidden(format!(
            "protected path is read-only: {}",
            canon_rel.display()
        )));
    }
    if let Some(lock_id) = has_active_file_lock(&root_canon, &canon_target)? {
        return Err(StoreError::Forbidden(format!(
            "locked: active lock '{lock_id}' blocks deleting {}",
            canon_rel.display()
        )));
    }
    if canon_target.is_dir() {
        if let Some(reason) = find_protected_descendant(&root_canon, &canon_target)? {
            return Err(StoreError::Forbidden(format!(
                "cannot delete directory '{}': {reason}",
                clean_rel.display()
            )));
        }
    }
    let ts = format!(
        "{}-{}",
        Local::now().format("%Y%m%d-%H%M%S"),
        Local::now().timestamp_subsec_nanos()
    );
    let trash_rel = PathBuf::from(".runtime/trash").join(&ts).join(&clean_rel);
    let trash_abs = root_canon.join(&trash_rel);
    if !trash_abs.starts_with(&root_canon) {
        return Err(StoreError::Forbidden("trash destination escapes workspace".into()));
    }
    if let Some(parent) = trash_abs.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::rename(&target, &trash_abs)?;
    Ok(SoftDeleteResult {
        path: clean_rel.to_string_lossy().replace('\\', "/"),
        trashed_to: trash_rel.to_string_lossy().replace('\\', "/"),
    })
}

fn inspect_git_repo(name: &str, rel_label: &str, dir: &Path) -> GitRepoStatus {
    let branch = Command::new("git")
        .args(["-C", &dir.to_string_lossy(), "rev-parse", "--abbrev-ref", "HEAD"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".into());

    let head = Command::new("git")
        .args(["-C", &dir.to_string_lossy(), "rev-parse", "--short", "HEAD"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".into());

    let dirty_files: Vec<String> = Command::new("git")
        .args(["-C", &dir.to_string_lossy(), "status", "--porcelain"])
        .output()
        .ok()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .map(|l| l.to_string())
                .filter(|l| !l.is_empty())
                .collect()
        })
        .unwrap_or_default();

    GitRepoStatus {
        name: name.to_string(),
        path: rel_label.to_string(),
        branch,
        head,
        dirty_count: dirty_files.len(),
        dirty_files,
    }
}

pub fn git_workspace_status(ws_root: &Path) -> Result<GitWorkspaceStatus, StoreError> {
    let root = inspect_git_repo("root", ".", ws_root);
    let mut submodules = Vec::new();

    if let Ok(out) = Command::new("git")
        .args([
            "-C",
            &ws_root.to_string_lossy(),
            "config",
            "--file",
            ".gitmodules",
            "--get-regexp",
            "path",
        ])
        .output()
    {
        if out.status.success() {
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                let mut parts = line.split_whitespace();
                let _key = parts.next();
                if let Some(sub_rel) = parts.next() {
                    let sub_dir = ws_root.join(sub_rel);
                    if sub_dir.is_dir() {
                        let name = sub_dir
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or(sub_rel);
                        submodules.push(inspect_git_repo(name, sub_rel, &sub_dir));
                    }
                }
            }
        }
    }

    Ok(GitWorkspaceStatus { root, submodules })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_full_repo_crud_and_originals_guard() {
        let dir = tempdir().unwrap();
        let ws = dir.path();

        let w = write_file(ws, "notes/test.md", "# hello\n", None).unwrap();
        assert_eq!(w.path, "notes/test.md");

        let r = read_file(ws, "notes/test.md").unwrap();
        assert_eq!(r.content, "# hello\n");
        assert!(!r.readonly);
        assert_eq!(r.write_state, "editable");

        let conflict = write_file(ws, "notes/test.md", "new", Some("deadbeef"));
        assert!(matches!(conflict, Err(StoreError::Conflict(_))));

        let ok_w = write_file(ws, "notes/test.md", "# updated\n", Some(&r.sha256)).unwrap();
        assert_ne!(ok_w.sha256, r.sha256);

        let orig_err = write_file(ws, "Lorebooks/SampleWork/originals/draft.md", "x", None);
        assert!(matches!(orig_err, Err(StoreError::Forbidden(_))));

        let trav_err = read_file(ws, "../etc/passwd");
        assert!(matches!(trav_err, Err(StoreError::Forbidden(_))));

        let del = soft_delete_file(ws, "notes/test.md").unwrap();
        assert!(!ws.join("notes/test.md").exists());
        assert!(ws.join(&del.trashed_to).is_file());
    }

    #[test]
    fn test_sensitive_files_and_lock_ledger_protection() {
        let dir = tempdir().unwrap();
        let ws = dir.path();

        for bad in [
            ".env",
            ".env.local",
            "sub/.env.production",
            "worker.env",
            "keys/server.key",
            "certs/ca.pem",
            ".npmrc",
            "credentials.json",
            ".git/config",
        ] {
            assert!(
                matches!(write_file(ws, bad, "secret", None), Err(StoreError::Forbidden(_))),
                "expected forbidden write for {bad}"
            );
            assert!(
                matches!(read_file(ws, bad), Err(StoreError::Forbidden(_))),
                "expected forbidden read for {bad}"
            );
        }

        // .tavernkit/locks.yaml may be read, never directly overwritten or deleted
        let proj = ws.join("Lorebooks/Sample");
        fs::create_dir_all(proj.join(".tavernkit")).unwrap();
        fs::write(proj.join("base.yaml"), "name: alpha\nnote: ok\n").unwrap();
        tavernkit_core::lock_target(
            &proj,
            "L-001",
            "base.yaml",
            tavernkit_core::LockKind::YamlKey,
            "name",
            "canon",
        )
        .unwrap();

        let ledger = read_file(ws, "Lorebooks/Sample/.tavernkit/locks.yaml").unwrap();
        assert!(ledger.readonly);
        assert_eq!(ledger.write_state, "protected");
        assert!(matches!(
            write_file(ws, "Lorebooks/Sample/.tavernkit/locks.yaml", "version: 1\nlocks: []\n", None),
            Err(StoreError::Forbidden(_))
        ));
        assert!(matches!(
            soft_delete_file(ws, "Lorebooks/Sample/.tavernkit/locks.yaml"),
            Err(StoreError::Forbidden(_))
        ));

        // Active lock blocks mutating locked key via generic file API, allows unlocked key
        assert!(matches!(
            write_file(ws, "Lorebooks/Sample/base.yaml", "name: tampered\nnote: ok\n", None),
            Err(StoreError::Forbidden(_))
        ));
        assert!(write_file(ws, "Lorebooks/Sample/base.yaml", "name: alpha\nnote: updated\n", None).is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn test_parent_symlink_escape_blocked_for_new_file() {
        let dir = tempdir().unwrap();
        let ws = dir.path().join("ws");
        let outside = dir.path().join("outside");
        fs::create_dir_all(&ws).unwrap();
        fs::create_dir_all(&outside).unwrap();
        std::os::unix::fs::symlink(&outside, ws.join("escape")).unwrap();

        let res = write_file(&ws, "escape/new_file.txt", "evil", None);
        assert!(matches!(res, Err(StoreError::Forbidden(_))));
        assert!(!outside.join("new_file.txt").exists());
    }

    #[test]
    fn test_directory_delete_and_corrupt_ledger_guards() {
        let dir = tempdir().unwrap();
        let ws = dir.path();
        let proj = ws.join("Lorebooks/Sample");
        fs::create_dir_all(proj.join("originals")).unwrap();
        fs::write(proj.join("originals/draft.md"), "readonly\n").unwrap();
        fs::write(proj.join("base.yaml"), "name: alpha\nnote: ok\n").unwrap();
        tavernkit_core::lock_target(
            &proj,
            "L-dir",
            "base.yaml",
            tavernkit_core::LockKind::YamlKey,
            "name",
            "canon",
        )
        .unwrap();

        // Deleting parent directory containing originals/, locks.yaml, or locked file must fail
        assert!(matches!(
            soft_delete_file(ws, "Lorebooks/Sample"),
            Err(StoreError::Forbidden(_))
        ));
        assert!(matches!(
            soft_delete_file(ws, "Lorebooks/Sample/.tavernkit"),
            Err(StoreError::Forbidden(_))
        ));

        // Corrupt lock ledger must fail closed on delete and write
        fs::write(proj.join(".tavernkit/locks.yaml"), "not: [valid: yaml\n").unwrap();
        assert!(matches!(
            soft_delete_file(ws, "Lorebooks/Sample/base.yaml"),
            Err(StoreError::Forbidden(_))
        ));
        assert!(matches!(
            write_file(ws, "Lorebooks/Sample/base.yaml", "name: beta\n", None),
            Err(StoreError::Forbidden(_))
        ));
    }

    #[cfg(unix)]
    #[test]
    fn test_internal_symlink_cannot_bypass_readonly_or_lock() {
        let dir = tempdir().unwrap();
        let ws = dir.path();
        let proj = ws.join("Lorebooks/Sample");
        fs::create_dir_all(proj.join("originals")).unwrap();
        fs::write(proj.join("originals/canon.md"), "keep\n").unwrap();
        fs::write(proj.join("base.yaml"), "name: alpha\n").unwrap();
        tavernkit_core::lock_target(
            &proj,
            "L-sym",
            "base.yaml",
            tavernkit_core::LockKind::YamlKey,
            "name",
            "canon",
        )
        .unwrap();
        std::os::unix::fs::symlink(proj.join("originals/canon.md"), ws.join("link_orig.md")).unwrap();
        std::os::unix::fs::symlink(proj.join("base.yaml"), ws.join("link_locked.yaml")).unwrap();

        assert!(matches!(
            write_file(ws, "link_orig.md", "tampered", None),
            Err(StoreError::Forbidden(_))
        ));
        assert!(matches!(
            soft_delete_file(ws, "link_orig.md"),
            Err(StoreError::Forbidden(_))
        ));
        assert!(matches!(
            write_file(ws, "link_locked.yaml", "name: tampered\n", None),
            Err(StoreError::Forbidden(_))
        ));
        assert!(matches!(
            soft_delete_file(ws, "link_locked.yaml"),
            Err(StoreError::Forbidden(_))
        ));
    }
}
