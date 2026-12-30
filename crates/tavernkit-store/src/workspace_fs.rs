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

fn normalize_rel_path(rel: &str) -> Result<PathBuf, StoreError> {
    let trimmed = rel.trim().trim_start_matches('/');
    let p = Path::new(trimmed);
    let mut clean = PathBuf::new();
    for comp in p.components() {
        match comp {
            Component::Normal(seg) => {
                let s = seg.to_string_lossy();
                if s == ".git" {
                    return Err(StoreError::Forbidden(".git access is forbidden".into()));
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
    rel.components().any(|c| {
        matches!(c, Component::Normal(s) if s.to_string_lossy().eq_ignore_ascii_case("originals"))
    })
}

fn resolve_checked(ws_root: &Path, rel: &str) -> Result<(PathBuf, PathBuf), StoreError> {
    let clean_rel = normalize_rel_path(rel)?;
    let root_canon = fs::canonicalize(ws_root)?;
    let target = root_canon.join(&clean_rel);
    if target.exists() {
        let target_canon = fs::canonicalize(&target)?;
        if !target_canon.starts_with(&root_canon) {
            return Err(StoreError::Forbidden("symlink escapes workspace root".into()));
        }
    }
    Ok((clean_rel, target))
}

fn sha256_hex(bytes: &[u8]) -> String {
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
        if SKIP_DIRS.contains(&name.as_str()) {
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
    Ok(FileContent {
        path: clean_rel.to_string_lossy().replace('\\', "/"),
        size: bytes.len(),
        sha256: sha256_hex(&bytes),
        readonly: is_readonly_rel(&clean_rel),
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
            "originals/ is read-only: {}",
            clean_rel.display()
        )));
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
        "tk_tmp_{}",
        Local::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    fs::write(&tmp, content.as_bytes())?;
    fs::rename(&tmp, &target)?;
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
    if is_readonly_rel(&clean_rel) {
        return Err(StoreError::Forbidden(format!(
            "originals/ is read-only: {}",
            clean_rel.display()
        )));
    }
    if !target.exists() {
        return Err(StoreError::NotFound(format!("not found: {rel}")));
    }
    let ts = Local::now().format("%Y%m%d-%H%M%S").to_string();
    let trash_rel = PathBuf::from(".runtime/trash").join(&ts).join(&clean_rel);
    let trash_abs = ws_root.join(&trash_rel);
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

        // Optimistic concurrency check
        let conflict = write_file(ws, "notes/test.md", "new", Some("deadbeef"));
        assert!(matches!(conflict, Err(StoreError::Conflict(_))));

        let ok_w = write_file(ws, "notes/test.md", "# updated\n", Some(&r.sha256)).unwrap();
        assert_ne!(ok_w.sha256, r.sha256);

        // originals/ guard
        let orig_err = write_file(ws, "Lorebooks/SampleWork/originals/draft.md", "x", None);
        assert!(matches!(orig_err, Err(StoreError::Forbidden(_))));

        // Path traversal guard
        let trav_err = read_file(ws, "../etc/passwd");
        assert!(matches!(trav_err, Err(StoreError::Forbidden(_))));

        // Soft delete moves to .runtime/trash/
        let del = soft_delete_file(ws, "notes/test.md").unwrap();
        assert!(!ws.join("notes/test.md").exists());
        assert!(ws.join(&del.trashed_to).is_file());
    }
}
