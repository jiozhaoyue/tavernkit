use crate::model::{BranchConfig, EntityDoc, ProjectConfig};
use serde_yaml::{Mapping, Value as YamlValue};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;
use walkdir::WalkDir;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("IO error at {0}: {1}")]
    Io(PathBuf, std::io::Error),
    #[error("YAML parse error at {0}: {1}")]
    Yaml(PathBuf, serde_yaml::Error),
    #[error("Branch not found: {0}")]
    BranchNotFound(String),
    #[error("Invalid project structure: {0}")]
    InvalidProject(String),
}

pub fn load_yaml_file(path: &Path) -> Result<YamlValue, CoreError> {
    let raw = fs::read_to_string(path).map_err(|e| CoreError::Io(path.to_path_buf(), e))?;
    serde_yaml::from_str(&raw).map_err(|e| CoreError::Yaml(path.to_path_buf(), e))
}

pub fn load_project_config(project_dir: &Path) -> Result<ProjectConfig, CoreError> {
    let p = project_dir.join("project.yaml");
    if !p.exists() {
        return Ok(ProjectConfig {
            name: project_dir
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "unnamed".into()),
            domains: vec![
                "characters".into(),
                "locations".into(),
                "events".into(),
                "relations".into(),
                "mechanics".into(),
            ],
            ..Default::default()
        });
    }
    let raw = fs::read_to_string(&p).map_err(|e| CoreError::Io(p.clone(), e))?;
    serde_yaml::from_str(&raw).map_err(|e| CoreError::Yaml(p, e))
}

pub fn load_branch_config(project_dir: &Path, branch: &str) -> Result<BranchConfig, CoreError> {
    let p = project_dir.join("branches").join(format!("{branch}.yaml"));
    if !p.exists() {
        return Err(CoreError::BranchNotFound(branch.to_string()));
    }
    let raw = fs::read_to_string(&p).map_err(|e| CoreError::Io(p.clone(), e))?;
    serde_yaml::from_str(&raw).map_err(|e| CoreError::Yaml(p, e))
}

pub fn merge_values(base: YamlValue, patch: YamlValue) -> YamlValue {
    match (base, patch) {
        (YamlValue::Mapping(mut b), YamlValue::Mapping(p)) => {
            for (k, v) in p {
                if let Some(existing) = b.remove(&k) {
                    b.insert(k, merge_values(existing, v));
                } else {
                    b.insert(k, v);
                }
            }
            YamlValue::Mapping(b)
        }
        (_, patch_val) => patch_val,
    }
}

pub fn discover_entity_dirs(root: &Path, domains: &[String]) -> Vec<(String, String, PathBuf)> {
    let entities_root = root.join("entities");
    if !entities_root.exists() {
        return Vec::new();
    }
    let domain_list: Vec<String> = if domains.is_empty() {
        vec![
            "characters".into(),
            "locations".into(),
            "events".into(),
            "relations".into(),
            "mechanics".into(),
        ]
    } else {
        domains.to_vec()
    };

    let mut out = Vec::new();
    for dom in domain_list {
        let dom_dir = entities_root.join(&dom);
        if !dom_dir.exists() {
            continue;
        }
        for entry in WalkDir::new(&dom_dir).min_depth(1).sort_by_file_name() {
            let Ok(e) = entry else { continue };
            if !e.file_type().is_dir() {
                continue;
            }
            let dir = e.path();
            let has_entity_marker = dir.join("base.yaml").exists()
                || dir.join("nsfw.yaml").exists()
                || dir.join("layers").is_dir();
            if has_entity_marker {
                if let Ok(rel) = dir.strip_prefix(&dom_dir) {
                    let id = rel.to_string_lossy().replace('\\', "/");
                    out.push((dom.clone(), id, dir.to_path_buf()));
                }
            }
        }
    }
    out
}

pub fn extract_display_name(data: &YamlValue, fallback: &str) -> String {
    if let YamlValue::Mapping(map) = data {
        for key in ["角色标识", "事件标识", "地点标识", "关系标识", "机制标识"] {
            if let Some(YamlValue::Mapping(sub)) = map.get(YamlValue::String(key.into())) {
                for name_key in ["全名", "名称"] {
                    if let Some(YamlValue::String(s)) = sub.get(YamlValue::String(name_key.into())) {
                        if !s.trim().is_empty() {
                            return s.trim().to_string();
                        }
                    }
                }
            }
        }
    }
    fallback.to_string()
}

#[derive(Debug, Clone, Default)]
pub struct LayerFilter {
    pub only_layers: Vec<String>,
    pub exclude_layers: Vec<String>,
}

impl LayerFilter {
    pub fn filter_stack(&self, stack: &[String]) -> Vec<String> {
        stack
            .iter()
            .filter(|layer| {
                if !self.only_layers.is_empty() && !self.only_layers.iter().any(|x| x == *layer) {
                    return false;
                }
                if self.exclude_layers.iter().any(|x| x == *layer) {
                    return false;
                }
                true
            })
            .cloned()
            .collect()
    }
}

fn resolve_workspace_node_dir(project_dir: &Path, node_id: &str) -> Option<PathBuf> {
    let mut cur = Some(project_dir.to_path_buf());
    for _ in 0..6 {
        let dir = cur?;
        let ws_file = dir.join("workspace.yaml");
        if ws_file.is_file() {
            if let Ok(raw) = fs::read_to_string(&ws_file) {
                if let Ok(YamlValue::Mapping(map)) = serde_yaml::from_str::<YamlValue>(&raw) {
                    if let Some(YamlValue::Sequence(nodes)) = map.get(YamlValue::String("nodes".into())) {
                        for item in nodes {
                            if let YamlValue::Mapping(nm) = item {
                                let id_ok = nm
                                    .get(YamlValue::String("id".into()))
                                    .and_then(|v| v.as_str())
                                    .map(|s| s.eq_ignore_ascii_case(node_id))
                                    .unwrap_or(false);
                                if id_ok {
                                    if let Some(rel) = nm.get(YamlValue::String("path".into())).and_then(|v| v.as_str()) {
                                        let mut p = dir.join(rel);
                                        if let Some(sub) = nm.get(YamlValue::String("project_subpath".into())).and_then(|v| v.as_str()) {
                                            p = p.join(sub);
                                        }
                                        if p.exists() {
                                            return Some(p);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            return None;
        }
        cur = dir.parent().map(|p| p.to_path_buf());
    }
    None
}

pub fn resolve_branch_entities(
    project_dir: &Path,
    branch: &str,
) -> Result<(ProjectConfig, BranchConfig, Vec<EntityDoc>), CoreError> {
    resolve_branch_entities_with_filter(project_dir, branch, &LayerFilter::default())
}

pub fn resolve_branch_entities_with_filter(
    project_dir: &Path,
    branch: &str,
    filter: &LayerFilter,
) -> Result<(ProjectConfig, BranchConfig, Vec<EntityDoc>), CoreError> {
    let cfg = load_project_config(project_dir)?;
    let mut bcfg = load_branch_config(project_dir, branch)?;
    let active_stack = filter.filter_stack(&bcfg.stack);
    bcfg.stack = active_stack.clone();

    let excluded: BTreeSet<String> = bcfg.exclude_entities.iter().cloned().collect();
    let shared_dir = cfg
        .shared_root
        .as_ref()
        .map(|s| project_dir.join(s))
        .filter(|p| p.exists());

    // Pre-resolve @node:layer roots referenced in active_stack
    let mut node_roots: std::collections::BTreeMap<String, PathBuf> = std::collections::BTreeMap::new();
    for layer in &active_stack {
        if let Some(stripped) = layer.strip_prefix('@') {
            if let Some((node_id, _)) = stripped.split_once(':') {
                if !node_roots.contains_key(node_id) {
                    if let Some(dir) = resolve_workspace_node_dir(project_dir, node_id) {
                        node_roots.insert(node_id.to_string(), dir);
                    }
                }
            }
        }
    }

    // Collect all candidate (domain, id) across shared, project, external_roots, and @node roots
    let mut keys: Vec<(String, String)> = Vec::new();
    let mut seen = BTreeSet::new();
    let mut add_root = |root_dir: &Path| {
        for (dom, id, _) in discover_entity_dirs(root_dir, &cfg.domains) {
            let full = format!("{dom}/{id}");
            if !excluded.contains(&full) && seen.insert((dom.clone(), id.clone())) {
                keys.push((dom, id));
            }
        }
    };

    if let Some(ref sd) = shared_dir {
        add_root(sd);
    }
    add_root(project_dir);
    for dir in node_roots.values() {
        add_root(dir);
    }
    for rel in bcfg.external_roots.values() {
        let p = project_dir.join(rel);
        if p.exists() {
            add_root(&p);
        }
    }

    let mut result = Vec::new();
    for (dom, id) in keys {
        let mut merged: Option<YamlValue> = None;
        let mut sources = Vec::new();

        for layer in &active_stack {
            let layer_path = if let Some(rest) = layer.strip_prefix("shared:") {
                shared_dir
                    .as_ref()
                    .map(|sd| sd.join("entities").join(&dom).join(&id).join(format!("{rest}.yaml")))
            } else if let Some(stripped) = layer.strip_prefix('@') {
                stripped.split_once(':').and_then(|(node_id, rest)| {
                    node_roots
                        .get(node_id)
                        .map(|nd| nd.join("entities").join(&dom).join(&id).join(format!("{rest}.yaml")))
                })
            } else if let Some((ext_key, rest)) = layer.split_once(':') {
                bcfg.external_roots
                    .get(ext_key)
                    .map(|r| project_dir.join(r).join("entities").join(&dom).join(&id).join(format!("{rest}.yaml")))
            } else {
                Some(project_dir.join("entities").join(&dom).join(&id).join(format!("{layer}.yaml")))
            };

            if let Some(lp) = layer_path {
                if lp.exists() {
                    let val = load_yaml_file(&lp)?;
                    merged = Some(match merged {
                        Some(cur) => merge_values(cur, val),
                        None => val,
                    });
                    sources.push(lp);
                }
            }
        }

        if let Some(data) = merged {
            let display_name = extract_display_name(&data, &id);
            result.push(EntityDoc {
                domain: dom,
                id,
                display_name,
                data,
                sources,
            });
        }
    }

    Ok((cfg, bcfg, result))
}

pub fn yaml_to_clean_string(val: &YamlValue) -> String {
    serde_yaml::to_string(val).unwrap_or_default()
}

pub fn extract_keywords_from_doc(doc: &EntityDoc) -> Vec<String> {
    let mut kws = vec![doc.display_name.clone()];
    if let YamlValue::Mapping(map) = &doc.data {
        for key in ["角色标识", "事件标识", "地点标识", "关系标识", "机制标识"] {
            if let Some(YamlValue::Mapping(sub)) = map.get(YamlValue::String(key.into())) {
                if let Some(YamlValue::Sequence(arr)) = sub.get(YamlValue::String("别名".into())) {
                    for item in arr {
                        if let YamlValue::String(s) = item {
                            if !s.trim().is_empty() && !kws.contains(s) {
                                kws.push(s.clone());
                            }
                        }
                    }
                }
            }
        }
    }
    kws
}

pub fn flatten_yaml_to_prose(val: &YamlValue, indent: usize) -> String {
    let mut out = String::new();
    match val {
        YamlValue::Mapping(map) => {
            for (k, v) in map {
                let ks = k.as_str().unwrap_or("");
                match v {
                    YamlValue::String(s) if s.trim().is_empty() => continue,
                    YamlValue::Sequence(arr) if arr.is_empty() => continue,
                    YamlValue::Mapping(m) if m.is_empty() => continue,
                    YamlValue::Null => continue,
                    YamlValue::String(s) => {
                        let pad = "  ".repeat(indent);
                        if s.contains('\n') {
                            out.push_str(&format!("{pad}- **{ks}**：
"));
                            for line in s.lines() {
                                out.push_str(&format!("{pad}  {line}
"));
                            }
                        } else {
                            out.push_str(&format!("{pad}- **{ks}**：{s}
"));
                        }
                    }
                    YamlValue::Sequence(arr) => {
                        let pad = "  ".repeat(indent);
                        out.push_str(&format!("{pad}- **{ks}**：
"));
                        for item in arr {
                            if let YamlValue::String(s) = item {
                                out.push_str(&format!("{pad}  - {s}
"));
                            } else {
                                out.push_str(&flatten_yaml_to_prose(item, indent + 1));
                            }
                        }
                    }
                    YamlValue::Mapping(_) => {
                        let pad = "  ".repeat(indent);
                        out.push_str(&format!("{pad}- **{ks}**：
"));
                        out.push_str(&flatten_yaml_to_prose(v, indent + 1));
                    }
                    other => {
                        let pad = "  ".repeat(indent);
                        out.push_str(&format!("{pad}- **{ks}**：{other:?}
"));
                    }
                }
            }
        }
        YamlValue::String(s) => out.push_str(s),
        _ => {}
    }
    out
}

pub fn list_branches(project_dir: &Path) -> Vec<String> {
    let bdir = project_dir.join("branches");
    if !bdir.exists() {
        return Vec::new();
    }
    let mut out = Vec::new();
    if let Ok(rd) = fs::read_dir(bdir) {
        for entry in rd.flatten() {
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str()) == Some("yaml") {
                if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                    out.push(stem.to_string());
                }
            }
        }
    }
    out.sort();
    out
}

#[allow(dead_code)]
fn _empty_mapping() -> Mapping {
    Mapping::new()
}
