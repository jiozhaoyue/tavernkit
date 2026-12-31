use crate::merge::{resolve_branch_entities, yaml_to_clean_string, CoreError};
use chrono::Utc;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveBookApplyResult {
    pub files_checked: usize,
    pub files_updated: Vec<String>,
}

fn validate_live_book_target(project_dir: &Path, rel: &str) -> Result<(String, PathBuf), CoreError> {
    let trimmed = rel.trim();
    if trimmed.is_empty() || trimmed.contains('\0') {
        return Err(CoreError::InvalidProject(format!(
            "Invalid LIVE_BOOK source path: '{rel}'"
        )));
    }
    let rel_path = Path::new(trimmed);
    if rel_path.is_absolute() {
        return Err(CoreError::InvalidProject(format!(
            "Absolute LIVE_BOOK source path forbidden: '{rel}'"
        )));
    }
    let mut clean = PathBuf::new();
    for comp in rel_path.components() {
        match comp {
            Component::Normal(seg) => {
                let s = seg.to_string_lossy();
                if s == ".git" || s.eq_ignore_ascii_case("originals") {
                    return Err(CoreError::InvalidProject(format!(
                        "Protected LIVE_BOOK source path forbidden: '{rel}'"
                    )));
                }
                clean.push(seg);
            }
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(CoreError::InvalidProject(format!(
                    "Path traversal in LIVE_BOOK source forbidden: '{rel}'"
                )));
            }
        }
    }
    if clean.as_os_str().is_empty() {
        return Err(CoreError::InvalidProject("Empty LIVE_BOOK source path".into()));
    }
    let root_canon = fs::canonicalize(project_dir)
        .map_err(|e| CoreError::Io(project_dir.to_path_buf(), e))?;
    let target = root_canon.join(&clean);
    if target.exists() {
        let target_canon =
            fs::canonicalize(&target).map_err(|e| CoreError::Io(target.clone(), e))?;
        if !target_canon.starts_with(&root_canon) {
            return Err(CoreError::InvalidProject(format!(
                "Symlink escape in LIVE_BOOK source forbidden: '{rel}'"
            )));
        }
    }
    let norm = clean.to_string_lossy().replace('\\', "/");
    Ok((norm, target))
}

pub fn export_live_book(project_dir: &Path, branch: &str) -> Result<String, CoreError> {
    let (cfg, bcfg, docs) = resolve_branch_entities(project_dir, branch)?;
    let mut out = String::new();
    out.push_str(&format!("# {} · LIVE BOOK (`{}`)\n\n", cfg.name, branch));
    out.push_str(&format!("> 分支说明：{}\n", bcfg.description));
    out.push_str(&format!("> 叠层栈：`{}`\n", bcfg.stack.join(" → ")));
    out.push_str("> 电脑端可直接编辑下方各层 YAML 代码块，保存后运行 `tavernkit live-book apply` 自动校验并回写原子真源。\n\n");

    let mut by_domain: BTreeMap<String, Vec<_>> = BTreeMap::new();
    for doc in docs {
        by_domain.entry(doc.domain.clone()).or_default().push(doc);
    }

    for (dom, list) in by_domain {
        out.push_str(&format!("## 域：{dom}\n\n"));
        for doc in list {
            out.push_str(&format!("### {} (`{}/{}`)\n\n", doc.display_name, doc.domain, doc.id));
            for src in &doc.sources {
                let rel = src
                    .strip_prefix(project_dir)
                    .map(|p| p.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_else(|_| src.to_string_lossy().replace('\\', "/"));
                let raw = fs::read_to_string(src).unwrap_or_else(|_| yaml_to_clean_string(&doc.data));
                out.push_str(&format!("<!-- tavernkit:source={rel} -->\n"));
                out.push_str("```yaml\n");
                out.push_str(raw.trim_end());
                out.push_str("\n```\n");
                out.push_str("<!-- /tavernkit:source -->\n\n");
            }
        }
    }
    Ok(out)
}

pub fn apply_live_book(project_dir: &Path, live_book_path: &Path) -> Result<LiveBookApplyResult, CoreError> {
    let content = fs::read_to_string(live_book_path)
        .map_err(|e| CoreError::Io(live_book_path.to_path_buf(), e))?;
    let re = Regex::new(
        r"(?s)<!-- tavernkit:source=([^\s>]+) -->\s*```yaml\r?\n(.*?)\r?\n```\s*<!-- /tavernkit:source -->",
    )
    .unwrap();

    let mut checked = 0usize;
    let mut updated = Vec::new();
    let mut pending: Vec<(PathBuf, String, String)> = Vec::new();

    for cap in re.captures_iter(&content) {
        let (rel, target) = validate_live_book_target(project_dir, &cap[1])?;
        if rel.eq_ignore_ascii_case(".tavernkit/locks.yaml") {
            return Err(CoreError::InvalidProject(
                "Direct LIVE_BOOK write to .tavernkit/locks.yaml is forbidden".into(),
            ));
        }
        let body = format!("{}\n", cap[2].trim_end());
        if !target.exists() {
            continue;
        }
        // Validate YAML syntax before writing anything
        let _: serde_yaml::Value =
            serde_yaml::from_str(&body).map_err(|e| CoreError::Yaml(target.clone(), e))?;
        checked += 1;
        let old = fs::read_to_string(&target).unwrap_or_default();
        if old.trim_end() != body.trim_end() {
            crate::locks::verify_pending_file_write(project_dir, &rel, &body)?;
            pending.push((target, rel, body));
        }
    }

    for (target, rel, body) in pending {
        let tmp = target.with_extension(format!(
            "yaml.tk_tmp_{}_{}",
            std::process::id(),
            Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        fs::write(&tmp, &body).map_err(|e| CoreError::Io(tmp.clone(), e))?;
        fs::rename(&tmp, &target).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            CoreError::Io(target.clone(), e)
        })?;
        updated.push(rel);
    }

    Ok(LiveBookApplyResult {
        files_checked: checked,
        files_updated: updated,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_apply_live_book_blocks_path_traversal_and_protected() {
        let dir = tempdir().unwrap();
        let proj = dir.path().join("proj");
        fs::create_dir_all(proj.join("entities")).unwrap();
        let outside = dir.path().join("outside.yaml");
        fs::write(&outside, "safe: true\n").unwrap();

        let lb = dir.path().join("evil.md");
        fs::write(
            &lb,
            "<!-- tavernkit:source=../outside.yaml -->\n```yaml\nsafe: false\n```\n<!-- /tavernkit:source -->\n",
        )
        .unwrap();
        assert!(apply_live_book(&proj, &lb).is_err());
        assert_eq!(fs::read_to_string(&outside).unwrap(), "safe: true\n");

        let lb_abs = dir.path().join("abs.md");
        fs::write(
            &lb_abs,
            format!(
                "<!-- tavernkit:source={} -->\n```yaml\nsafe: false\n```\n<!-- /tavernkit:source -->\n",
                outside.display()
            ),
        )
        .unwrap();
        assert!(apply_live_book(&proj, &lb_abs).is_err());
    }
}
