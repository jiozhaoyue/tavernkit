use crate::merge::{flatten_yaml_to_prose, resolve_branch_entities_with_filter, CoreError, LayerFilter};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct PromptExportOptions {
    pub branch: String,
    pub filter: LayerFilter,
    pub prepend: Option<PathBuf>,
    pub title: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptExportManifest {
    pub project: String,
    pub branch: String,
    pub active_layers: Vec<String>,
    pub excluded_layers: Vec<String>,
    pub entity_count: usize,
    pub char_count: usize,
    pub byte_count: usize,
    pub estimated_tokens: usize,
    pub sha256: String,
    pub built_at: String,
    pub output_file: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prepend_file: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptExportOutput {
    pub out_file: PathBuf,
    pub manifest_file: PathBuf,
    pub manifest: PromptExportManifest,
    #[serde(skip_serializing)]
    pub content: String,
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    format!("{:x}", h.finalize())
}

pub fn estimate_tokens(text: &str) -> usize {
    let mut cjk = 0usize;
    let mut other = 0usize;
    for ch in text.chars() {
        let cp = ch as u32;
        if (0x4E00..=0x9FFF).contains(&cp)
            || (0x3400..=0x4DBF).contains(&cp)
            || (0x3000..=0x30FF).contains(&cp)
            || (0xFF00..=0xFFEF).contains(&cp)
        {
            cjk += 1;
        } else {
            other += 1;
        }
    }
    ((cjk as f64) * 0.72 + (other as f64) * 0.28).ceil() as usize
}

fn domain_label(domain: &str) -> (&str, usize) {
    match domain {
        "mechanics" => ("世界观与核心机制", 0),
        "characters" => ("角色设定", 1),
        "locations" => ("地点与据点", 2),
        "events" => ("时间线与事件", 3),
        "relations" => ("关系网", 4),
        other => (other, 99),
    }
}

pub fn export_system_prompt(
    project_dir: &Path,
    opts: &PromptExportOptions,
    out_dir: &Path,
    filename: Option<&str>,
) -> Result<PromptExportOutput, CoreError> {
    let (cfg, bcfg, docs) =
        resolve_branch_entities_with_filter(project_dir, &opts.branch, &opts.filter)?;

    let mut content = String::new();
    if let Some(ref prepend_path) = opts.prepend {
        let pre = fs::read_to_string(prepend_path)
            .map_err(|e| CoreError::Io(prepend_path.clone(), e))?;
        content.push_str(pre.trim_end());
        content.push_str("\n\n");
    }

    let heading = opts
        .title
        .clone()
        .unwrap_or_else(|| format!("{} [{}]", cfg.name, opts.branch));
    content.push_str(&format!("# {heading}\n\n"));

    let mut grouped: BTreeMap<(usize, String), Vec<String>> = BTreeMap::new();
    for doc in &docs {
        let (label, order) = domain_label(&doc.domain);
        let prose = flatten_yaml_to_prose(&doc.data, 0);
        if prose.trim().is_empty() {
            continue;
        }
        let section = format!("### {}\n\n{}\n", doc.display_name, prose.trim_end());
        grouped
            .entry((order, label.to_string()))
            .or_default()
            .push(section);
    }

    for ((_, label), items) in grouped {
        content.push_str(&format!("## {label}\n\n"));
        for item in items {
            content.push_str(&item);
            content.push('\n');
        }
    }

    fs::create_dir_all(out_dir).map_err(|e| CoreError::Io(out_dir.to_path_buf(), e))?;
    let out_name = filename
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("{}__{}.system.md", cfg.name, opts.branch));
    let out_file = out_dir.join(&out_name);
    fs::write(&out_file, content.as_bytes()).map_err(|e| CoreError::Io(out_file.clone(), e))?;

    let manifest = PromptExportManifest {
        project: cfg.name,
        branch: opts.branch.clone(),
        active_layers: bcfg.stack,
        excluded_layers: opts.filter.exclude_layers.clone(),
        entity_count: docs.len(),
        char_count: content.chars().count(),
        byte_count: content.len(),
        estimated_tokens: estimate_tokens(&content),
        sha256: sha256_hex(content.as_bytes()),
        built_at: Utc::now().to_rfc3339(),
        output_file: out_name,
        prepend_file: opts.prepend.as_ref().map(|p| p.display().to_string()),
    };

    let manifest_file = out_dir.join("manifest.json");
    let manifest_json = serde_json::to_string_pretty(&manifest).unwrap();
    fs::write(&manifest_file, manifest_json)
        .map_err(|e| CoreError::Io(manifest_file.clone(), e))?;

    Ok(PromptExportOutput {
        out_file,
        manifest_file,
        manifest,
        content,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_export_system_prompt_excludes_base_layer() {
        let dir = tempdir().unwrap();
        let proj = dir.path().join("demo");
        fs::create_dir_all(proj.join("branches")).unwrap();
        fs::create_dir_all(proj.join("entities/characters/hero/layers")).unwrap();

        fs::write(proj.join("project.yaml"), "name: Demo\n").unwrap();
        fs::write(
            proj.join("branches/main.yaml"),
            "description: main\nstack:\n  - base\n  - layers/au_main\n",
        )
        .unwrap();
        fs::write(
            proj.join("entities/characters/hero/base.yaml"),
            "角色标识:\n  全名: 原著角色\n原著事实: 应该被排除\n",
        )
        .unwrap();
        fs::write(
            proj.join("entities/characters/hero/layers/au_main.yaml"),
            "角色标识:\n  全名: 原著角色\n正史增量: 仅保留原创设定\n",
        )
        .unwrap();

        let out_dir = dir.path().join("out");
        let opts = PromptExportOptions {
            branch: "main".into(),
            filter: LayerFilter {
                only_layers: vec![],
                exclude_layers: vec!["base".into()],
            },
            prepend: None,
            title: None,
        };
        let res = export_system_prompt(&proj, &opts, &out_dir, Some("demo.system.md")).unwrap();
        assert!(res.content.contains("仅保留原创设定"));
        assert!(!res.content.contains("应该被排除"));
        assert_eq!(res.manifest.entity_count, 1);
        assert!(res.out_file.is_file());
        assert!(res.manifest_file.is_file());
    }
}
