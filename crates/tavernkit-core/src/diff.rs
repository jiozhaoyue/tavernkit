use crate::merge::{resolve_branch_entities, yaml_to_clean_string, CoreError};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BranchDiffItem {
    pub key: String,
    pub display_name: String,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub sources: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BranchDiffReport {
    pub from: String,
    pub to: String,
    pub added_count: usize,
    pub removed_count: usize,
    pub changed_count: usize,
    pub added: Vec<BranchDiffItem>,
    pub removed: Vec<BranchDiffItem>,
    pub changed: Vec<BranchDiffItem>,
}

pub fn diff_branches(
    project_dir: &Path,
    from: &str,
    to: &str,
) -> Result<BranchDiffReport, CoreError> {
    let (_, _, from_docs) = resolve_branch_entities(project_dir, from)?;
    let (_, _, to_docs) = resolve_branch_entities(project_dir, to)?;

    let from_map: BTreeMap<String, (&crate::model::EntityDoc, String)> = from_docs
        .iter()
        .map(|d| (format!("{}/{}", d.domain, d.id), (d, yaml_to_clean_string(&d.data))))
        .collect();
    let to_map: BTreeMap<String, (&crate::model::EntityDoc, String)> = to_docs
        .iter()
        .map(|d| (format!("{}/{}", d.domain, d.id), (d, yaml_to_clean_string(&d.data))))
        .collect();

    let mut added = Vec::new();
    let mut removed = Vec::new();
    let mut changed = Vec::new();

    for (k, (doc, _)) in &to_map {
        if !from_map.contains_key(k) {
            added.push(BranchDiffItem {
                key: k.clone(),
                display_name: doc.display_name.clone(),
                sources: Vec::new(),
            });
        }
    }
    for (k, (doc, _)) in &from_map {
        if !to_map.contains_key(k) {
            removed.push(BranchDiffItem {
                key: k.clone(),
                display_name: doc.display_name.clone(),
                sources: Vec::new(),
            });
        }
    }
    for (k, (to_doc, to_yaml)) in &to_map {
        if let Some((_, from_yaml)) = from_map.get(k) {
            if from_yaml != to_yaml {
                changed.push(BranchDiffItem {
                    key: k.clone(),
                    display_name: to_doc.display_name.clone(),
                    sources: to_doc
                        .sources
                        .iter()
                        .map(|p| {
                            p.strip_prefix(project_dir)
                                .unwrap_or(p)
                                .to_string_lossy()
                                .replace('\\', "/")
                        })
                        .collect(),
                });
            }
        }
    }

    Ok(BranchDiffReport {
        from: from.to_string(),
        to: to.to_string(),
        added_count: added.len(),
        removed_count: removed.len(),
        changed_count: changed.len(),
        added,
        removed,
        changed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn diff_branches_reports_added_removed_changed() {
        let tmp = tempdir().unwrap();
        let proj = tmp.path();
        fs::create_dir_all(proj.join("branches")).unwrap();
        fs::create_dir_all(proj.join("entities/characters/hero/layers")).unwrap();
        fs::create_dir_all(proj.join("entities/characters/extra/layers")).unwrap();
        fs::write(proj.join("project.yaml"), "name: demo\ndomains: [characters]\n").unwrap();
        fs::write(proj.join("branches/a.yaml"), "stack: [base]\n").unwrap();
        fs::write(proj.join("branches/b.yaml"), "stack: [base, layers/au]\n").unwrap();
        fs::write(proj.join("entities/characters/hero/base.yaml"), "姓名: Alice\n").unwrap();
        fs::write(proj.join("entities/characters/hero/layers/au.yaml"), "姓名: Alice AU\n").unwrap();
        fs::write(proj.join("entities/characters/extra/layers/au.yaml"), "姓名: Bob\n").unwrap();

        let rep = diff_branches(proj, "a", "b").unwrap();
        assert_eq!(rep.added_count, 1);
        assert_eq!(rep.changed_count, 1);
        assert_eq!(rep.removed_count, 0);
        assert_eq!(rep.changed[0].sources[0], "entities/characters/hero/base.yaml");
    }
}
