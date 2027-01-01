use crate::graph::build_graph;
use crate::live_book::export_live_book;
use crate::merge::{extract_keywords_from_doc, flatten_yaml_to_prose, resolve_branch_entities, CoreError};
use crate::model::{BuildManifest, WorldInfoBook, WorldInfoEntry};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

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
}

fn extract_inject_config(data: &serde_yaml::Value) -> (InjectConfig, serde_yaml::Value) {
    let mut cfg = InjectConfig::default();
    let mut cleaned = data.clone();
    if let serde_yaml::Value::Mapping(ref mut map) = cleaned {
        let key = serde_yaml::Value::String("注入配置".into());
        if let Some(serde_yaml::Value::Mapping(ic)) = map.remove(&key) {
            cfg.constant = ic.get(serde_yaml::Value::String("constant".into())).and_then(|v| v.as_bool());
            cfg.position = ic.get(serde_yaml::Value::String("position".into())).and_then(|v| v.as_u64()).map(|n| n as usize);
            cfg.depth = ic.get(serde_yaml::Value::String("depth".into())).and_then(|v| v.as_u64()).map(|n| n as usize);
            cfg.role = ic.get(serde_yaml::Value::String("role".into())).and_then(|v| v.as_u64()).map(|n| n as usize);
            cfg.order = ic.get(serde_yaml::Value::String("order".into())).and_then(|v| v.as_u64()).map(|n| n as usize);
        }
    }
    (cfg, cleaned)
}

pub fn build_branch(project_dir: &Path, branch: &str, out_root: &Path) -> Result<BuildOutput, CoreError> {
    let (cfg, bcfg, docs) = resolve_branch_entities(project_dir, branch)?;
    let out_dir = out_root.join(&cfg.name).join(branch);
    fs::create_dir_all(&out_dir).map_err(|e| CoreError::Io(out_dir.clone(), e))?;

    let mut entries = BTreeMap::new();
    let mut compact = format!("# {} ({})

", cfg.name, branch);

    for (idx, doc) in docs.iter().enumerate() {
        let (inject, cleaned_data) = extract_inject_config(&doc.data);
        let prose = flatten_yaml_to_prose(&cleaned_data, 0);
        let kws = extract_keywords_from_doc(doc);
        let comment = format!("[{}] {}", doc.domain, doc.display_name);
        entries.insert(
            idx.to_string(),
            WorldInfoEntry {
                uid: idx,
                key: kws,
                keysecondary: Vec::new(),
                comment: comment.clone(),
                content: prose.clone(),
                constant: inject.constant.unwrap_or(doc.domain == "mechanics"),
                selective: true,
                order: inject.order.unwrap_or(100 + idx),
                position: inject.position.unwrap_or(0),
                depth: inject.depth,
                role: inject.role,
                disable: false,
            },
        );
        compact.push_str(&format!("## {comment}

{prose}
"));
    }

    let wb = WorldInfoBook {
        name: format!("{} [{}]", cfg.name, branch),
        entries,
    };
    let wb_json = serde_json::to_string_pretty(&wb).unwrap();
    let live_md = export_live_book(project_dir, branch)?;
    let graph = build_graph(project_dir, branch)?;
    let graph_json = serde_json::to_string_pretty(&graph).unwrap();

    let mut artifacts = BTreeMap::new();
    let write_artifact = |name: &str, data: &[u8], artifacts: &mut BTreeMap<String, String>| -> Result<(), CoreError> {
        let p = out_dir.join(name);
        fs::write(&p, data).map_err(|e| CoreError::Io(p, e))?;
        artifacts.insert(name.to_string(), sha256_hex(data));
        Ok(())
    };

    write_artifact(&format!("worldbook.{branch}.json"), wb_json.as_bytes(), &mut artifacts)?;
    write_artifact(&format!("LIVE_BOOK.{branch}.md"), live_md.as_bytes(), &mut artifacts)?;
    write_artifact(&format!("compact.{branch}.md"), compact.as_bytes(), &mut artifacts)?;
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
            "name: demo
domains: [characters]
governance:
  canon_base_forbid_user: true
",
        )
        .unwrap();
        fs::write(
            proj.join("branches/canon_pure.yaml"),
            "description: pure
stack: [base]
",
        )
        .unwrap();
        fs::write(
            proj.join("branches/main.yaml"),
            "description: main
stack: [base, layers/au_main]
",
        )
        .unwrap();
        fs::write(
            proj.join("entities/characters/hero/base.yaml"),
            "角色标识:
  全名: 测试角色
  别名: [测试]
",
        )
        .unwrap();
        fs::write(
            proj.join("entities/characters/hero/layers/au_main.yaml"),
            "称呼演进:
  初识: '{{user}}同学'
",
        )
        .unwrap();

        let rep = check_project(proj).unwrap();
        assert_eq!(rep.errors, 0);

        // Quick notes lossless refresh
        let qn = proj.join("QUICK_NOTES.md");
        sync_quick_notes(proj, &qn).unwrap();
        let cur = fs::read_to_string(&qn).unwrap();
        let edited_qn = cur.replace(
            "### characters/hero · 测试角色
",
            "### characters/hero · 测试角色
- 手机随手记关键词
",
        );
        fs::write(&qn, edited_qn).unwrap();
        let res = sync_quick_notes(proj, &qn).unwrap();
        assert_eq!(res.preserved_sections, 1);
        assert!(fs::read_to_string(&qn).unwrap().contains("手机随手记关键词"));

        // Build dist matrix & LIVE_BOOK roundtrip
        let out = build_branch(proj, "main", &proj.join("dist")).unwrap();
        assert_eq!(out.manifest.entity_count, 1);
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
    fn inject_config_overrides_entry_and_strips_from_prose() {
        let tmp = tempdir().unwrap();
        let proj = tmp.path();
        fs::create_dir_all(proj.join("branches")).unwrap();
        fs::create_dir_all(proj.join("entities/mechanics/guard")).unwrap();
        fs::write(proj.join("project.yaml"), "name: demo\ndomains: [mechanics]\n").unwrap();
        fs::write(proj.join("branches/main.yaml"), "description: main\nstack: [base]\n").unwrap();
        fs::write(
            proj.join("entities/mechanics/guard/base.yaml"),
            "机制标识:\n  名称: 护栏\n注入配置:\n  constant: true\n  position: 4\n  depth: 0\n  role: 0\n  order: 999\n规则正文:\n  核心原则: 正文内容\n",
        )
        .unwrap();

        let out = build_branch(proj, "main", &proj.join("dist")).unwrap();
        let raw = fs::read_to_string(out.out_dir.join("worldbook.main.json")).unwrap();
        let wb: WorldInfoBook = serde_json::from_str(&raw).unwrap();
        let entry = wb.entries.get("0").unwrap();
        assert!(entry.constant);
        assert_eq!(entry.position, 4);
        assert_eq!(entry.depth, Some(0));
        assert_eq!(entry.role, Some(0));
        assert_eq!(entry.order, 999);
        assert!(!entry.content.contains("注入配置"));
        assert!(entry.content.contains("正文内容"));
    }
}
