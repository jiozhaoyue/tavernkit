use crate::merge::CoreError;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
struct WorkspaceManifest {
    #[serde(default)]
    nodes: Vec<WorkspaceNode>,
}

#[derive(Debug, Clone, Deserialize)]
struct WorkspaceNode {
    id: String,
    path: String,
    #[serde(default)]
    project_subpath: Option<String>,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    rating: String,
    #[serde(default)]
    depends_on: Vec<String>,
    #[serde(default)]
    assets: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EmittedWorkspace {
    pub unit_id: String,
    pub output_file: PathBuf,
    pub folder_count: usize,
    pub folders: Vec<String>,
}

fn node_root_rel(node: &WorkspaceNode) -> String {
    match &node.project_subpath {
        Some(sub) if !sub.trim().is_empty() => format!("{}/{}", node.path.trim_end_matches('/'), sub.trim_start_matches('/')),
        _ => node.path.trim_end_matches('/').to_string(),
    }
}

fn discover_branch_external_refs(unit_dir: &Path) -> BTreeSet<String> {
    let mut refs = BTreeSet::new();
    let branches_dir = unit_dir.join("branches");
    if !branches_dir.is_dir() {
        return refs;
    }
    if let Ok(entries) = fs::read_dir(&branches_dir) {
        for entry in entries.flatten() {
            if entry.path().extension().and_then(|s| s.to_str()) != Some("yaml") {
                continue;
            }
            if let Ok(raw) = fs::read_to_string(entry.path()) {
                if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&raw) {
                    if let Some(ext) = val.get("external_roots").and_then(|v| v.as_mapping()) {
                        for (k, _) in ext {
                            if let Some(ks) = k.as_str() {
                                refs.insert(ks.to_string());
                            }
                        }
                    }
                    if let Some(stack) = val.get("stack").and_then(|v| v.as_sequence()) {
                        for item in stack {
                            if let Some(s) = item.as_str() {
                                if let Some(rest) = s.strip_prefix('@') {
                                    let node_id = rest.split(':').next().unwrap_or("").trim();
                                    if !node_id.is_empty() {
                                        refs.insert(node_id.to_string());
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    refs
}

pub fn emit_editor_workspace(
    workspace_dir: &Path,
    unit_id: Option<&str>,
    emit_all: bool,
) -> Result<Vec<EmittedWorkspace>, CoreError> {
    let ws_yaml = workspace_dir.join("workspace.yaml");
    let raw = fs::read_to_string(&ws_yaml).map_err(|e| CoreError::Io(ws_yaml.clone(), e))?;
    let manifest: WorkspaceManifest =
        serde_yaml::from_str(&raw).map_err(|e| CoreError::Yaml(ws_yaml, e))?;
    let by_id: BTreeMap<String, &WorkspaceNode> =
        manifest.nodes.iter().map(|n| (n.id.clone(), n)).collect();

    let targets: Vec<&WorkspaceNode> = if emit_all {
        manifest.nodes.iter().collect()
    } else if let Some(id) = unit_id {
        let node = by_id.get(id).ok_or_else(|| {
            CoreError::InvalidProject(format!("Unit '{id}' not found in workspace.yaml"))
        })?;
        vec![*node]
    } else {
        return Err(CoreError::InvalidProject(
            "Provide a unit_id or pass --all".into(),
        ));
    };

    let out_dir = workspace_dir.join(".runtime").join("workspaces");
    fs::create_dir_all(&out_dir).map_err(|e| CoreError::Io(out_dir.clone(), e))?;

    let mut results = Vec::new();
    for node in targets {
        let mut folders_json = Vec::new();
        let mut folder_paths = Vec::new();
        let mut seen_rel = BTreeSet::new();

        let mut push_folder = |label: String, rel: String| {
            let full = workspace_dir.join(&rel);
            if full.exists() && seen_rel.insert(rel.clone()) {
                // Relative from .runtime/workspaces/<id>.code-workspace back to workspace root
                let ws_rel = format!("../../{rel}");
                folders_json.push(json!({ "name": label, "path": ws_rel }));
                folder_paths.push(rel);
            }
        };

        let main_rel = node_root_rel(node);
        push_folder(format!("[Main] {} (Lorebook)", node.id), main_rel.clone());

        for (facet, rel) in &node.assets {
            push_folder(format!("[Facet] {} ({})", node.id, facet), rel.clone());
        }

        let mut dep_ids: Vec<String> = node.depends_on.clone();
        let ext_refs = discover_branch_external_refs(&workspace_dir.join(&main_rel));
        for r in ext_refs {
            if by_id.contains_key(&r) && !dep_ids.contains(&r) {
                dep_ids.push(r);
            }
        }

        for dep_id in dep_ids {
            if let Some(dep) = by_id.get(&dep_id) {
                let tag = if dep.rating == "nsfw" {
                    "[Dep:NSFW-Isolated]"
                } else {
                    "[Dep]"
                };
                push_folder(format!("{tag} {} ({})", dep.id, dep.kind), node_root_rel(dep));
            }
        }

        let payload = json!({
            "folders": folders_json,
            "settings": {
                "files.readonlyInclude": {
                    "**/originals/**": true,
                    "**/.tavernkit/locks.yaml": true
                },
                "files.exclude": {
                    "**/.git": true,
                    "**/node_modules": true,
                    "**/target": true,
                    "**/__pycache__": true
                }
            }
        });

        let out_file = out_dir.join(format!("{}.code-workspace", node.id));
        let txt = serde_json::to_string_pretty(&payload)
            .map_err(|e| CoreError::InvalidProject(e.to_string()))?;
        fs::write(&out_file, format!("{txt}\n"))
            .map_err(|e| CoreError::Io(out_file.clone(), e))?;

        results.push(EmittedWorkspace {
            unit_id: node.id.clone(),
            output_file: out_file,
            folder_count: folder_paths.len(),
            folders: folder_paths,
        });
    }

    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_emit_editor_workspace() {
        let dir = tempdir().unwrap();
        fs::create_dir_all(dir.path().join("Lorebooks/sample_work/branches")).unwrap();
        fs::create_dir_all(dir.path().join("Lorebooks/shared")).unwrap();
        fs::create_dir_all(dir.path().join("Characters/sample_work")).unwrap();
        fs::write(
            dir.path().join("workspace.yaml"),
            r#"
nodes:
  - id: shared
    path: Lorebooks/shared
    kind: shared
    rating: sfw
  - id: sample_work
    path: Lorebooks/sample_work
    kind: work
    rating: sfw
    depends_on: [shared]
    assets:
      character_card: Characters/sample_work
"#,
        )
        .unwrap();

        let emitted = emit_editor_workspace(dir.path(), Some("sample_work"), false).unwrap();
        assert_eq!(emitted.len(), 1);
        assert_eq!(emitted[0].folder_count, 3);
        assert!(emitted[0].output_file.exists());
    }
}
