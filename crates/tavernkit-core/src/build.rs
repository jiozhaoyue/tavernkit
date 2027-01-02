use crate::graph::build_graph;
use crate::live_book::export_live_book;
use crate::merge::{
    extract_display_name, extract_keywords_from_doc, flatten_yaml_to_prose, load_yaml_file,
    resolve_branch_entities, CoreError,
};
use crate::model::{BuildManifest, EntityDoc, WorldInfoBook, WorldInfoEntry};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_yaml::Value as YamlValue;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum CompileMode {
    #[default]
    Layered,
    Merged,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildOutput {
    pub out_dir: PathBuf,
    pub manifest: BuildManifest,
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    format!("{:x}", h.finalize())
}

#[derive(Debug, Default)]
struct InjectConfig {
    constant: Option<bool>,
    position: Option<usize>,
    depth: Option<usize>,
    role: Option<usize>,
    order: Option<usize>,
    exclude_recursion: Option<bool>,
    prevent_recursion: Option<bool>,
    delay_until_recursion: Option<usize>,
    ignore_budget: Option<bool>,
    selective: Option<bool>,
    selective_logic: Option<usize>,
    scan_depth: Option<usize>,
    match_whole_words: Option<bool>,
    case_sensitive: Option<bool>,
    group: Option<String>,
    outlet_name: Option<String>,
    character_filter: Option<serde_json::Value>,
    extra_keys: Vec<String>,
    keysecondary: Vec<String>,
}

fn get_map_key<'a>(map: &'a serde_yaml::Mapping, names: &[&str]) -> Option<&'a YamlValue> {
    for name in names {
        if let Some(v) = map.get(YamlValue::String((*name).into())) {
            return Some(v);
        }
    }
    None
}

fn parse_delay_until_recursion(val: &YamlValue) -> Option<usize> {
    match val {
        YamlValue::Bool(true) => Some(1),
        YamlValue::Bool(false) | YamlValue::Null => None,
        YamlValue::Number(n) => n.as_u64().map(|u| u as usize).filter(|&u| u > 0),
        _ => None,
    }
}

fn extract_str_list(val: &YamlValue) -> Vec<String> {
    match val {
        YamlValue::Sequence(arr) => arr
            .iter()
            .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
            .filter(|s| !s.is_empty())
            .collect(),
        YamlValue::String(s) if !s.trim().is_empty() => vec![s.trim().to_string()],
        _ => Vec::new(),
    }
}

fn extract_inject_config(data: &YamlValue) -> (InjectConfig, YamlValue) {
    let mut cfg = InjectConfig::default();
    let mut cleaned = data.clone();
    if let YamlValue::Mapping(ref mut map) = cleaned {
        let key = YamlValue::String("注入配置".into());
        if let Some(YamlValue::Mapping(ic)) = map.remove(&key) {
            cfg.constant = get_map_key(&ic, &["constant"]).and_then(|v| v.as_bool());
            cfg.position = get_map_key(&ic, &["position"])
                .and_then(|v| v.as_u64())
                .map(|n| n as usize);
            cfg.depth = get_map_key(&ic, &["depth"])
                .and_then(|v| v.as_u64())
                .map(|n| n as usize);
            cfg.role = get_map_key(&ic, &["role"])
                .and_then(|v| v.as_u64())
                .map(|n| n as usize);
            cfg.order = get_map_key(&ic, &["order"])
                .and_then(|v| v.as_u64())
                .map(|n| n as usize);
            cfg.exclude_recursion = get_map_key(&ic, &["excludeRecursion", "exclude_recursion"])
                .and_then(|v| v.as_bool());
            cfg.prevent_recursion = get_map_key(&ic, &["preventRecursion", "prevent_recursion"])
                .and_then(|v| v.as_bool());
            cfg.delay_until_recursion =
                get_map_key(&ic, &["delayUntilRecursion", "delay_until_recursion"])
                    .and_then(parse_delay_until_recursion);
            cfg.ignore_budget = get_map_key(&ic, &["ignoreBudget", "ignore_budget"])
                .and_then(|v| v.as_bool());
            cfg.selective = get_map_key(&ic, &["selective"]).and_then(|v| v.as_bool());
            cfg.selective_logic = get_map_key(&ic, &["selectiveLogic", "selective_logic"])
                .and_then(|v| v.as_u64())
                .map(|n| n as usize);
            cfg.scan_depth = get_map_key(&ic, &["scanDepth", "scan_depth"])
                .and_then(|v| v.as_u64())
                .map(|n| n as usize);
            cfg.match_whole_words = get_map_key(&ic, &["matchWholeWords", "match_whole_words"])
                .and_then(|v| v.as_bool());
            cfg.case_sensitive = get_map_key(&ic, &["caseSensitive", "case_sensitive"])
                .and_then(|v| v.as_bool());
            cfg.group = get_map_key(&ic, &["group"])
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            cfg.outlet_name = get_map_key(&ic, &["outletName", "outlet_name"])
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            cfg.character_filter = get_map_key(&ic, &["characterFilter", "character_filter"])
                .and_then(|v| serde_json::to_value(v).ok());
            if let Some(kv) = get_map_key(&ic, &["key", "keys"]) {
                cfg.extra_keys = extract_str_list(kv);
            }
            if let Some(ksv) = get_map_key(&ic, &["keysecondary", "key_secondary"]) {
                cfg.keysecondary = extract_str_list(ksv);
            }
        }
    }
    (cfg, cleaned)
}

fn layer_label_from_source(source: &Path) -> String {
    let stem = source
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("layer");
    let parent = source
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .unwrap_or("");
    if matches!(parent, "layers" | "stages" | "branches") {
        format!("{parent}/{stem}")
    } else {
        stem.to_string()
    }
}

fn merge_unique_keys(mut base: Vec<String>, extra: Vec<String>) -> Vec<String> {
    for k in extra {
        if !k.trim().is_empty() && !base.iter().any(|existing| existing == &k) {
            base.push(k);
        }
    }
    base
}

fn build_world_info_entry(
    uid: usize,
    domain: &str,
    comment: String,
    keys: Vec<String>,
    inject: InjectConfig,
    prose: String,
) -> WorldInfoEntry {
    WorldInfoEntry {
        uid,
        key: merge_unique_keys(keys, inject.extra_keys),
        keysecondary: inject.keysecondary,
        comment,
        content: prose,
        constant: inject.constant.unwrap_or(domain == "mechanics"),
        selective: inject.selective.unwrap_or(true),
        order: inject.order.unwrap_or(100 + uid),
        position: inject.position.unwrap_or(0),
        depth: inject.depth,
        role: inject.role,
        disable: false,
        exclude_recursion: inject.exclude_recursion.unwrap_or(false),
        prevent_recursion: inject.prevent_recursion.unwrap_or(false),
        delay_until_recursion: inject.delay_until_recursion,
        ignore_budget: inject.ignore_budget.unwrap_or(false),
        selective_logic: inject.selective_logic,
        scan_depth: inject.scan_depth,
        match_whole_words: inject.match_whole_words,
        case_sensitive: inject.case_sensitive,
        group: inject.group,
        outlet_name: inject.outlet_name,
        character_filter: inject.character_filter,
    }
}

pub fn compile_branch_entries(
    docs: &[EntityDoc],
    mode: CompileMode,
) -> Result<(BTreeMap<String, WorldInfoEntry>, String), CoreError> {
    let mut entries = BTreeMap::new();
    let mut compact_parts = Vec::new();
    let mut uid = 0usize;

    for doc in docs {
        match mode {
            CompileMode::Merged => {
                let (inject, cleaned_data) = extract_inject_config(&doc.data);
                let prose = flatten_yaml_to_prose(&cleaned_data, 0);
                let kws = extract_keywords_from_doc(doc);
                let comment = format!("[{}] {}", doc.domain, doc.display_name);
                compact_parts.push(format!("## {comment}\n\n{prose}\n"));
                entries.insert(
                    uid.to_string(),
                    build_world_info_entry(uid, &doc.domain, comment, kws, inject, prose),
                );
                uid += 1;
            }
            CompileMode::Layered => {
                if doc.sources.is_empty() {
                    let (inject, cleaned_data) = extract_inject_config(&doc.data);
                    let prose = flatten_yaml_to_prose(&cleaned_data, 0);
                    let kws = extract_keywords_from_doc(doc);
                    let comment = format!("[{}] {}", doc.domain, doc.display_name);
                    compact_parts.push(format!("## {comment}\n\n{prose}\n"));
                    entries.insert(
                        uid.to_string(),
                        build_world_info_entry(uid, &doc.domain, comment, kws, inject, prose),
                    );
                    uid += 1;
                    continue;
                }

                for src in &doc.sources {
                    let layer_val = load_yaml_file(src)?;
                    let (inject, cleaned_data) = extract_inject_config(&layer_val);
                    let prose = flatten_yaml_to_prose(&cleaned_data, 0);
                    let layer_label = layer_label_from_source(src);
                    let layer_display = extract_display_name(&layer_val, &doc.display_name);
                    let layer_doc = EntityDoc {
                        domain: doc.domain.clone(),
                        id: doc.id.clone(),
                        display_name: layer_display,
                        data: layer_val,
                        sources: vec![src.clone()],
                    };
                    let mut kws = extract_keywords_from_doc(&layer_doc);
                    if !doc.display_name.is_empty() && !kws.contains(&doc.display_name) {
                        kws.insert(0, doc.display_name.clone());
                    }
                    let comment = if layer_label == "base" {
                        format!("[{}] {}", doc.domain, doc.display_name)
                    } else {
                        format!("[{}] {} · {layer_label}", doc.domain, doc.display_name)
                    };
                    compact_parts.push(format!("## {comment}\n\n{prose}\n"));
                    entries.insert(
                        uid.to_string(),
                        build_world_info_entry(uid, &doc.domain, comment, kws, inject, prose),
                    );
                    uid += 1;
                }
            }
        }
    }

    Ok((entries, compact_parts.join("")))
}

pub fn build_branch(
    project_dir: &Path,
    branch: &str,
    out_root: &Path,
) -> Result<BuildOutput, CoreError> {
    build_branch_with_mode(project_dir, branch, out_root, CompileMode::Layered)
}

pub fn build_branch_with_mode(
    project_dir: &Path,
    branch: &str,
    out_root: &Path,
    mode: CompileMode,
) -> Result<BuildOutput, CoreError> {
    let (cfg, bcfg, docs) = resolve_branch_entities(project_dir, branch)?;
    let out_dir = out_root.join(&cfg.name).join(branch);
    fs::create_dir_all(&out_dir).map_err(|e| CoreError::Io(out_dir.clone(), e))?;

    let (entries, body) = compile_branch_entries(&docs, mode)?;
    let compact = format!("# {} ({})\n\n{body}", cfg.name, branch);

    let wb = WorldInfoBook {
        name: format!("{} [{}]", cfg.name, branch),
        entries,
    };
    let wb_json = serde_json::to_string_pretty(&wb).unwrap();
    let live_md = export_live_book(project_dir, branch)?;
    let graph = build_graph(project_dir, branch)?;
    let graph_json = serde_json::to_string_pretty(&graph).unwrap();

    let mut artifacts = BTreeMap::new();
    let write_artifact =
        |name: &str, data: &[u8], artifacts: &mut BTreeMap<String, String>| -> Result<(), CoreError> {
            let p = out_dir.join(name);
            fs::write(&p, data).map_err(|e| CoreError::Io(p, e))?;
            artifacts.insert(name.to_string(), sha256_hex(data));
            Ok(())
        };

    write_artifact(
        &format!("worldbook.{branch}.json"),
        wb_json.as_bytes(),
        &mut artifacts,
    )?;
    write_artifact(
        &format!("LIVE_BOOK.{branch}.md"),
        live_md.as_bytes(),
        &mut artifacts,
    )?;
    write_artifact(
        &format!("compact.{branch}.md"),
        compact.as_bytes(),
        &mut artifacts,
    )?;
    write_artifact("graph.json", graph_json.as_bytes(), &mut artifacts)?;

    let manifest = BuildManifest {
        project: cfg.name,
        branch: branch.to_string(),
        built_at: Utc::now().to_rfc3339(),
        stack: bcfg.stack,
        entity_count: docs.len(),
        artifacts,
    };
    let manifest_json = serde_json::to_string_pretty(&manifest).unwrap();
    let mp = out_dir.join("manifest.json");
    fs::write(&mp, manifest_json.as_bytes()).map_err(|e| CoreError::Io(mp, e))?;

    Ok(BuildOutput { out_dir, manifest })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::check_project;
    use crate::live_book::apply_live_book;
    use crate::quick_notes::sync_quick_notes;
    use tempfile::tempdir;

    #[test]
    fn full_pipeline_roundtrip_and_zero_user_gate() {
        let tmp = tempdir().unwrap();
        let proj = tmp.path();
        fs::create_dir_all(proj.join("branches")).unwrap();
        fs::create_dir_all(proj.join("entities/characters/hero/layers")).unwrap();
        fs::write(
            proj.join("project.yaml"),
            "name: demo\ndomains: [characters]\ngovernance:\n  canon_base_forbid_user: true\n",
        )
        .unwrap();
        fs::write(
            proj.join("branches/canon_pure.yaml"),
            "description: pure\nstack: [base]\n",
        )
        .unwrap();
        fs::write(
            proj.join("branches/main.yaml"),
            "description: main\nstack: [base, layers/au_main]\n",
        )
        .unwrap();
        fs::write(
            proj.join("entities/characters/hero/base.yaml"),
            "角色标识:\n  全名: 测试角色\n  别名: [测试]\n",
        )
        .unwrap();
        fs::write(
            proj.join("entities/characters/hero/layers/au_main.yaml"),
            "称呼演进:\n  初识: '{{user}}同学'\n",
        )
        .unwrap();

        let rep = check_project(proj).unwrap();
        assert_eq!(rep.errors, 0);

        let qn = proj.join("QUICK_NOTES.md");
        sync_quick_notes(proj, &qn).unwrap();
        let cur = fs::read_to_string(&qn).unwrap();
        let edited_qn = cur.replace(
            "### characters/hero · 测试角色\n",
            "### characters/hero · 测试角色\n- 手机随手记关键词\n",
        );
        fs::write(&qn, edited_qn).unwrap();
        let res = sync_quick_notes(proj, &qn).unwrap();
        assert_eq!(res.preserved_sections, 1);
        assert!(fs::read_to_string(&qn).unwrap().contains("手机随手记关键词"));

        // Default layered build emits independent entries per layer with official recursion defaults
        let out = build_branch(proj, "main", &proj.join("dist")).unwrap();
        assert_eq!(out.manifest.entity_count, 1);
        let raw_wb = fs::read_to_string(out.out_dir.join("worldbook.main.json")).unwrap();
        let wb: WorldInfoBook = serde_json::from_str(&raw_wb).unwrap();
        assert_eq!(wb.entries.len(), 2);
        let base_entry = wb.entries.get("0").unwrap();
        let au_entry = wb.entries.get("1").unwrap();
        assert!(!base_entry.exclude_recursion);
        assert!(!base_entry.prevent_recursion);
        assert!(au_entry.comment.contains("layers/au_main"));
        assert!(au_entry.content.contains("{{user}}同学"));

        // Merged mode remains available explicitly
        let out_m =
            build_branch_with_mode(proj, "main", &proj.join("dist_merged"), CompileMode::Merged)
                .unwrap();
        let raw_m = fs::read_to_string(out_m.out_dir.join("worldbook.main.json")).unwrap();
        let wb_m: WorldInfoBook = serde_json::from_str(&raw_m).unwrap();
        assert_eq!(wb_m.entries.len(), 1);

        let lb_path = out.out_dir.join("LIVE_BOOK.main.md");
        let lb = fs::read_to_string(&lb_path).unwrap();
        let lb_edited = lb.replace("测试角色", "测试角色改");
        fs::write(&lb_path, lb_edited).unwrap();
        let apply = apply_live_book(proj, &lb_path).unwrap();
        assert_eq!(apply.files_updated.len(), 1);
        assert!(fs::read_to_string(proj.join("entities/characters/hero/base.yaml"))
            .unwrap()
            .contains("测试角色改"));
    }

    #[test]
    fn inject_config_passes_through_official_recursion_flags() {
        let tmp = tempdir().unwrap();
        let proj = tmp.path();
        fs::create_dir_all(proj.join("branches")).unwrap();
        fs::create_dir_all(proj.join("entities/mechanics/guard")).unwrap();
        fs::write(proj.join("project.yaml"), "name: demo\ndomains: [mechanics]\n").unwrap();
        fs::write(proj.join("branches/main.yaml"), "description: main\nstack: [base]\n").unwrap();
        fs::write(
            proj.join("entities/mechanics/guard/base.yaml"),
            "机制标识:\n  名称: 护栏\n注入配置:\n  constant: true\n  position: 4\n  depth: 0\n  role: 0\n  order: 999\n  excludeRecursion: true\n  prevent_recursion: true\n  delayUntilRecursion: 2\n  ignoreBudget: true\n  key: [护栏规则]\n规则正文:\n  核心原则: 正文内容\n",
        )
        .unwrap();

        let out = build_branch(proj, "main", &proj.join("dist")).unwrap();
        let raw = fs::read_to_string(out.out_dir.join("worldbook.main.json")).unwrap();
        assert!(raw.contains("\"excludeRecursion\": true"));
        assert!(raw.contains("\"preventRecursion\": true"));
        assert!(raw.contains("\"delayUntilRecursion\": 2"));
        assert!(raw.contains("\"ignoreBudget\": true"));

        let wb: WorldInfoBook = serde_json::from_str(&raw).unwrap();
        let entry = wb.entries.get("0").unwrap();
        assert!(entry.constant);
        assert_eq!(entry.position, 4);
        assert_eq!(entry.depth, Some(0));
        assert_eq!(entry.role, Some(0));
        assert_eq!(entry.order, 999);
        assert!(entry.exclude_recursion);
        assert!(entry.prevent_recursion);
        assert_eq!(entry.delay_until_recursion, Some(2));
        assert!(entry.ignore_budget);
        assert!(entry.key.contains(&"护栏规则".to_string()));
        assert!(!entry.content.contains("注入配置"));
        assert!(entry.content.contains("正文内容"));
    }
}
