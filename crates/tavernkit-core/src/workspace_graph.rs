use crate::check::{CheckIssue, Severity};
use crate::graph::{GraphEdge, GraphNode};
use crate::merge::CoreError;
use serde::{Deserialize, Serialize};
use serde_yaml::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceGraphData {
    pub workspace: String,
    pub scope: String,
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceCheckReport {
    pub workspace: String,
    pub node_count: usize,
    pub link_count: usize,
    pub errors: usize,
    pub warnings: usize,
    pub issues: Vec<CheckIssue>,
}

#[derive(Debug, Default)]
struct ParsedNode {
    id: String,
    path: String,
    kind: String,
    rating: String,
    git: bool,
    depends_on: Vec<String>,
    assets: BTreeMap<String, String>,
}

fn load_workspace_yaml(workspace_root: &Path) -> Result<(String, Vec<ParsedNode>, Vec<String>, Vec<String>), CoreError> {
    let ws_path = workspace_root.join("workspace.yaml");
    if !ws_path.is_file() {
        return Err(CoreError::Io(
            ws_path.clone(),
            std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("missing workspace.yaml under {}", workspace_root.display()),
            ),
        ));
    }
    let raw = fs::read_to_string(&ws_path).map_err(|e| CoreError::Io(ws_path.clone(), e))?;
    let val: Value = serde_yaml::from_str(&raw).map_err(|e| CoreError::Yaml(ws_path.clone(), e))?;
    let ws_name = val
        .get("workspace")
        .and_then(|v| v.as_str())
        .unwrap_or("workspace")
        .to_string();

    let mut nodes = Vec::new();
    if let Some(seq) = val.get("nodes").and_then(|v| v.as_sequence()) {
        for item in seq {
            let id = match item.get("id").and_then(|v| v.as_str()) {
                Some(s) if !s.trim().is_empty() => s.trim().to_string(),
                _ => continue,
            };
            let path = item.get("path").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let kind = item.get("kind").and_then(|v| v.as_str()).unwrap_or("module").to_string();
            let rating = item.get("rating").and_then(|v| v.as_str()).unwrap_or("sfw").to_lowercase();
            let git = item.get("git").and_then(|v| v.as_bool()).unwrap_or(false);
            let depends_on = item
                .get("depends_on")
                .and_then(|v| v.as_sequence())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_str().map(|s| s.trim().to_string()))
                        .collect()
                })
                .unwrap_or_default();
            let mut assets = BTreeMap::new();
            if let Some(map) = item.get("assets").and_then(|v| v.as_mapping()) {
                for (k, v) in map {
                    if let (Some(ks), Some(vs)) = (k.as_str(), v.as_str()) {
                        assets.insert(ks.to_string(), vs.replace('\\', "/"));
                    }
                }
            }
            nodes.push(ParsedNode {
                id,
                path: path.replace('\\', "/"),
                kind,
                rating,
                git,
                depends_on,
                assets,
            });
        }
    }

    let skills = val
        .get("skills_sources")
        .and_then(|v| v.as_sequence())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.get("id").and_then(|s| s.as_str()).map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();

    let remotes = val
        .get("archive_remotes")
        .and_then(|v| v.as_mapping())
        .map(|m| {
            m.keys()
                .filter_map(|k| k.as_str().map(|s| s.to_string()))
                .filter(|k| k != "mode" && k != "bisync_tombstoned")
                .collect()
        })
        .unwrap_or_default();

    Ok((ws_name, nodes, skills, remotes))
}

/// Builds an L1 (ecosystem/externals) + L2 (modules, facets, Git boundaries, SFW->NSFW isolation) workspace graph (`TK-GRAPH-003`).
pub fn build_workspace_graph(workspace_root: &Path) -> Result<WorkspaceGraphData, CoreError> {
    let (ws_name, ws_nodes, skills, remotes) = load_workspace_yaml(workspace_root)?;
    let mut nodes = Vec::new();
    let mut edges = Vec::new();

    let rating_map: BTreeMap<&str, &str> = ws_nodes
        .iter()
        .map(|n| (n.id.as_str(), n.rating.as_str()))
        .collect();

    // L1 ecosystem anchor
    nodes.push(GraphNode {
        id: format!("workspace:{ws_name}"),
        kind: "workspace".into(),
        label: ws_name.clone(),
        domain: None,
        layers: vec!["L1".into()],
    });
    for sk in &skills {
        let sid = format!("skill:{sk}");
        nodes.push(GraphNode {
            id: sid.clone(),
            kind: "skill_source".into(),
            label: sk.clone(),
            domain: None,
            layers: vec!["L1".into()],
        });
        edges.push(GraphEdge {
            from: format!("workspace:{ws_name}"),
            to: sid,
            relation: "syncs_skill".into(),
        });
    }
    for rm in &remotes {
        let rid = format!("remote:{rm}");
        nodes.push(GraphNode {
            id: rid.clone(),
            kind: "archive_remote".into(),
            label: rm.clone(),
            domain: None,
            layers: vec!["L1".into()],
        });
        edges.push(GraphEdge {
            from: format!("workspace:{ws_name}"),
            to: rid,
            relation: "archives_to".into(),
        });
    }

    // L2 registered module nodes, dependencies, Git boundaries, and facets
    for n in &ws_nodes {
        let mut layers = vec!["L2".into()];
        if !n.path.is_empty() {
            layers.push(n.path.clone());
        }
        if n.git {
            layers.push("repo_boundary".into());
        }
        nodes.push(GraphNode {
            id: n.id.clone(),
            kind: n.kind.clone(),
            label: n.id.clone(),
            domain: Some(n.rating.clone()),
            layers,
        });
        edges.push(GraphEdge {
            from: format!("workspace:{ws_name}"),
            to: n.id.clone(),
            relation: "contains".into(),
        });
        for dep in &n.depends_on {
            let dst_rating = rating_map.get(dep.as_str()).copied().unwrap_or("sfw");
            let relation = if n.rating == "sfw" && dst_rating == "nsfw" {
                "isolation_boundary"
            } else {
                "depends_on"
            };
            edges.push(GraphEdge {
                from: n.id.clone(),
                to: dep.clone(),
                relation: relation.into(),
            });
        }
        for (facet, fpath) in &n.assets {
            let fid = format!("facet:{}:{facet}", n.id);
            nodes.push(GraphNode {
                id: fid.clone(),
                kind: "facet".into(),
                label: format!("{} ({facet})", n.id),
                domain: Some(n.rating.clone()),
                layers: vec!["L2".into(), fpath.clone()],
            });
            edges.push(GraphEdge {
                from: fid,
                to: n.id.clone(),
                relation: "facet_of".into(),
            });
        }
    }

    Ok(WorkspaceGraphData {
        workspace: ws_name,
        scope: "workspace".into(),
        nodes,
        edges,
    })
}

/// Validates bidirectional consistency between `link.yaml` facets and `workspace.yaml`,
/// and enforces SFW -> NSFW isolation across registered dependencies (`TK-GRAPH-004`).
pub fn check_workspace_links(workspace_root: &Path) -> Result<WorkspaceCheckReport, CoreError> {
    let (ws_name, ws_nodes, _, _) = load_workspace_yaml(workspace_root)?;
    let mut issues = Vec::new();

    let node_ids: BTreeSet<&str> = ws_nodes.iter().map(|n| n.id.as_str()).collect();
    let rating_map: BTreeMap<&str, &str> = ws_nodes
        .iter()
        .map(|n| (n.id.as_str(), n.rating.as_str()))
        .collect();

    // 1. Check cross-node dependency validity and SFW -> NSFW firewall
    let mut expected_facets: BTreeMap<String, String> = BTreeMap::new();
    for n in &ws_nodes {
        for dep in &n.depends_on {
            if !node_ids.contains(dep.as_str()) {
                issues.push(CheckIssue {
                    severity: Severity::Error,
                    gate: "workspace_dep_missing".into(),
                    path: "workspace.yaml".into(),
                    message: format!("Node '{}' depends_on unregistered node '{dep}'", n.id),
                });
                continue;
            }
            let dst_rating = rating_map.get(dep.as_str()).copied().unwrap_or("sfw");
            if n.rating == "sfw" && dst_rating == "nsfw" {
                issues.push(CheckIssue {
                    severity: Severity::Error,
                    gate: "isolation_boundary".into(),
                    path: "workspace.yaml".into(),
                    message: format!("Forbidden SFW -> NSFW dependency: '{}' -> '{dep}'", n.id),
                });
            }
        }
        for (facet, rel_path) in &n.assets {
            let full = workspace_root.join(rel_path);
            if !full.exists() {
                issues.push(CheckIssue {
                    severity: Severity::Warning,
                    gate: "facet_path_missing".into(),
                    path: rel_path.clone(),
                    message: format!("Declared facet '{facet}' for node '{}' does not exist on disk", n.id),
                });
            } else {
                expected_facets.insert(rel_path.trim_end_matches('/').to_string(), n.id.clone());
            }
        }
    }

    // 2. Scan link.yaml files under the 4 standard facet roots
    let mut link_count = 0usize;
    for root_name in ["Lorebooks", "Characters", "Regex", "Scripts"] {
        let dir = workspace_root.join(root_name);
        if !dir.is_dir() {
            continue;
        }
        for entry in walkdir::WalkDir::new(&dir).max_depth(4).into_iter().flatten() {
            let p = entry.path();
            if p.file_name().and_then(|s| s.to_str()) != Some("link.yaml") {
                continue;
            }
            link_count += 1;
            let rel_dir = p
                .parent()
                .and_then(|par| par.strip_prefix(workspace_root).ok())
                .map(|r| r.to_string_lossy().replace('\\', "/"))
                .unwrap_or_default();
            let rel_file = p
                .strip_prefix(workspace_root)
                .unwrap_or(p)
                .to_string_lossy()
                .replace('\\', "/");

            let raw = match fs::read_to_string(p) {
                Ok(s) => s,
                Err(e) => {
                    issues.push(CheckIssue {
                        severity: Severity::Error,
                        gate: "link_yaml_read".into(),
                        path: rel_file,
                        message: e.to_string(),
                    });
                    continue;
                }
            };
            let val: Value = match serde_yaml::from_str(&raw) {
                Ok(v) => v,
                Err(e) => {
                    issues.push(CheckIssue {
                        severity: Severity::Error,
                        gate: "link_yaml_syntax".into(),
                        path: rel_file,
                        message: e.to_string(),
                    });
                    continue;
                }
            };
            let target_id = val
                .get("node_id")
                .or_else(|| val.get("id"))
                .or_else(|| val.get("project_id"))
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .unwrap_or_default();

            if target_id.is_empty() || !node_ids.contains(target_id.as_str()) {
                issues.push(CheckIssue {
                    severity: Severity::Warning,
                    gate: "orphan_link".into(),
                    path: rel_file,
                    message: format!("link.yaml references missing or unregistered node_id '{target_id}'"),
                });
                continue;
            }
            if let Some(expected) = expected_facets.get(&rel_dir) {
                if expected != &target_id {
                    issues.push(CheckIssue {
                        severity: Severity::Error,
                        gate: "link_mismatch".into(),
                        path: rel_file,
                        message: format!(
                            "link.yaml declares node_id '{target_id}', but workspace.yaml maps '{rel_dir}' to '{expected}'"
                        ),
                    });
                }
            }
        }
    }

    let errors = issues.iter().filter(|i| i.severity == Severity::Error).count();
    let warnings = issues.iter().filter(|i| i.severity == Severity::Warning).count();

    Ok(WorkspaceCheckReport {
        workspace: ws_name,
        node_count: ws_nodes.len(),
        link_count,
        errors,
        warnings,
        issues,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn workspace_graph_and_links_catch_isolation_orphan_and_mismatch() {
        let tmp = tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("Characters/alpha")).unwrap();
        fs::create_dir_all(root.join("Regex/orphan")).unwrap();

        fs::write(
            root.join("workspace.yaml"),
            r#"
workspace: demo
nodes:
  - id: alpha
    path: Lorebooks/alpha
    kind: work
    rating: sfw
    git: true
    depends_on: [beta]
    assets:
      character_card: Characters/alpha
  - id: beta
    path: Lorebooks/beta
    kind: module
    rating: nsfw
    git: false
skills_sources:
  - id: tw
archive_remotes:
  gd: gd:demo
  mode: one_way_copy_with_backup_dir
"#,
        )
        .unwrap();

        fs::write(root.join("Characters/alpha/link.yaml"), "node_id: beta\n").unwrap();
        fs::write(root.join("Regex/orphan/link.yaml"), "node_id: ghost\n").unwrap();

        let g = build_workspace_graph(root).unwrap();
        assert_eq!(g.scope, "workspace");
        assert!(g.edges.iter().any(|e| e.relation == "isolation_boundary" && e.from == "alpha" && e.to == "beta"));
        assert!(g.edges.iter().any(|e| e.relation == "facet_of" && e.to == "alpha"));

        let rep = check_workspace_links(root).unwrap();
        assert!(rep.issues.iter().any(|i| i.gate == "isolation_boundary"));
        assert!(rep.issues.iter().any(|i| i.gate == "link_mismatch"));
        assert!(rep.issues.iter().any(|i| i.gate == "orphan_link"));
        assert_eq!(rep.errors, 2);
        assert_eq!(rep.warnings, 1);
    }
}
