use crate::merge::{discover_entity_dirs, extract_display_name, load_project_config, load_yaml_file, CoreError};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickNotesSyncResult {
    pub total_slots: usize,
    pub preserved_sections: usize,
    pub orphaned_sections: usize,
}

fn parse_existing_sections(raw: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let mut cur_key: Option<String> = None;
    let mut buf = Vec::new();
    for line in raw.lines() {
        if line.starts_with("## ") || line.starts_with("### ") {
            if let Some(k) = cur_key.take() {
                let body = buf.join("
").trim().to_string();
                if !body.is_empty() {
                    map.insert(k, body);
                }
            }
            cur_key = Some(line.trim().to_string());
            buf.clear();
        } else if cur_key.is_some() {
            buf.push(line.to_string());
        }
    }
    if let Some(k) = cur_key {
        let body = buf.join("
").trim().to_string();
        if !body.is_empty() {
            map.insert(k, body);
        }
    }
    map
}

pub fn sync_quick_notes(project_dir: &Path, target_file: &Path) -> Result<QuickNotesSyncResult, CoreError> {
    let cfg = load_project_config(project_dir)?;
    let entities = discover_entity_dirs(project_dir, &cfg.domains);

    let mut existing = if target_file.exists() {
        let raw = fs::read_to_string(target_file)
            .map_err(|e| CoreError::Io(target_file.to_path_buf(), e))?;
        parse_existing_sections(&raw)
    } else {
        BTreeMap::new()
    };

    let mut out = String::new();
    out.push_str(&format!("# {} · 极细颗粒度速记池（QUICK_NOTES）

", cfg.name));
    out.push_str("> 手机/电脑随时搜名字直达敲关键词，永不直接污染真源。运行 `tavernkit quick-notes sync` 自动随目录/叠层刷新骨架并 100% 保留已写内容。

");

    let mut preserved = 0usize;
    let mut emit_section = |out: &mut String, heading: &str| {
        out.push_str(heading);
        out.push('\n');
        if let Some(body) = existing.remove(heading) {
            out.push_str(&body);
            out.push_str("

");
            preserved += 1;
        } else {
            out.push('\n');
        }
    };

    emit_section(&mut out, "## 随手丢（待自动分拣）");

    out.push_str("## 架构与叠层调整

");
    for h in [
        "### 架构 · 目录嵌套调整",
        "### 架构 · Lorebook叠层与分支",
        "### 架构 · 跨作品蓝图同步",
        "### 架构 · 工具链与多端同步",
    ] {
        emit_section(&mut out, h);
    }

    let mut total_slots = 5usize;
    let mut by_dom: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for (dom, id, dir) in entities {
        let base_p = dir.join("base.yaml");
        let disp = if base_p.exists() {
            load_yaml_file(&base_p)
                .map(|v| extract_display_name(&v, &id))
                .unwrap_or_else(|_| id.clone())
        } else {
            id.clone()
        };
        by_dom.entry(dom).or_default().push((id, disp));
    }

    for (dom, items) in by_dom {
        out.push_str(&format!("## 实体细项 · {dom}

"));
        for (id, disp) in items {
            let h = format!("### {dom}/{id} · {disp}");
            emit_section(&mut out, &h);
            total_slots += 1;
        }
    }

    // Preserve any orphaned notes from renamed/deleted entities
    let mut orphaned = 0usize;
    let leftover: Vec<(String, String)> = existing
        .into_iter()
        .filter(|(k, _)| !k.starts_with("## 架构") && !k.starts_with("## 实体细项") && !k.starts_with("## 已迁移"))
        .collect();
    if !leftover.is_empty() {
        out.push_str("## 已迁移或改名项暂存

");
        for (k, v) in leftover {
            out.push_str(&format!("{k}
{v}

"));
            orphaned += 1;
        }
    }

    if let Some(parent) = target_file.parent() {
        fs::create_dir_all(parent).map_err(|e| CoreError::Io(parent.to_path_buf(), e))?;
    }
    fs::write(target_file, out).map_err(|e| CoreError::Io(target_file.to_path_buf(), e))?;

    Ok(QuickNotesSyncResult {
        total_slots,
        preserved_sections: preserved,
        orphaned_sections: orphaned,
    })
}
