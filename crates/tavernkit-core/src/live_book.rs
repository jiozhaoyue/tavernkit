use crate::merge::{resolve_branch_entities, yaml_to_clean_string, CoreError};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveBookApplyResult {
    pub files_checked: usize,
    pub files_updated: Vec<String>,
}

pub fn export_live_book(project_dir: &Path, branch: &str) -> Result<String, CoreError> {
    let (cfg, bcfg, docs) = resolve_branch_entities(project_dir, branch)?;
    let mut out = String::new();
    out.push_str(&format!("# {} · LIVE BOOK (`{}`)

", cfg.name, branch));
    out.push_str(&format!("> 分支说明：{}
", bcfg.description));
    out.push_str(&format!("> 叠层栈：`{}`
", bcfg.stack.join(" → ")));
    out.push_str("> 电脑端可直接编辑下方各层 YAML 代码块，保存后运行 `tavernkit live-book apply` 自动校验并回写原子真源。

");

    let mut by_domain: BTreeMap<String, Vec<_>> = BTreeMap::new();
    for doc in docs {
        by_domain.entry(doc.domain.clone()).or_default().push(doc);
    }

    for (dom, list) in by_domain {
        out.push_str(&format!("## 域：{dom}

"));
        for doc in list {
            out.push_str(&format!("### {} (`{}/{}`)

", doc.display_name, doc.domain, doc.id));
            for src in &doc.sources {
                let rel = src
                    .strip_prefix(project_dir)
                    .map(|p| p.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_else(|_| src.to_string_lossy().replace('\\', "/"));
                let raw = fs::read_to_string(src).unwrap_or_else(|_| yaml_to_clean_string(&doc.data));
                out.push_str(&format!("<!-- tavernkit:source={} -->
", rel));
                out.push_str("```yaml
");
                out.push_str(raw.trim_end());
                out.push_str("
```
");
                out.push_str("<!-- /tavernkit:source -->

");
            }
        }
    }
    Ok(out)
}

pub fn apply_live_book(project_dir: &Path, live_book_path: &Path) -> Result<LiveBookApplyResult, CoreError> {
    let content = fs::read_to_string(live_book_path)
        .map_err(|e| CoreError::Io(live_book_path.to_path_buf(), e))?;
    let re = Regex::new(
        r"(?s)<!-- tavernkit:source=([^\s>]+) -->\s*```yaml
?
(.*?)
?
```\s*<!-- /tavernkit:source -->",
    )
    .unwrap();

    let mut checked = 0usize;
    let mut updated = Vec::new();
    let mut pending: Vec<(std::path::PathBuf, String, String)> = Vec::new();

    for cap in re.captures_iter(&content) {
        let rel = cap[1].trim().to_string();
        let body = format!("{}
", cap[2].trim_end());
        let target = if Path::new(&rel).is_absolute() {
            Path::new(&rel).to_path_buf()
        } else {
            project_dir.join(&rel)
        };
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
        let tmp = target.with_extension("yaml.tmp");
        fs::write(&tmp, &body).map_err(|e| CoreError::Io(tmp.clone(), e))?;
        fs::rename(&tmp, &target).map_err(|e| CoreError::Io(target.clone(), e))?;
        updated.push(rel);
    }

    Ok(LiveBookApplyResult {
        files_checked: checked,
        files_updated: updated,
    })
}
