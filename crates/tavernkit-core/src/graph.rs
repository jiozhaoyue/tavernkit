use crate::merge::{list_branches, load_branch_config, load_project_config, resolve_branch_entities, CoreError};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: String,
    pub kind: String,
    pub label: String,
    pub domain: Option<String>,
    pub layers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphEdge {
    pub from: String,
    pub to: String,
    pub relation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphData {
    pub project: String,
    pub branch: String,
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
}

pub fn build_graph(project_dir: &Path, branch: &str) -> Result<GraphData, CoreError> {
    let cfg = load_project_config(project_dir)?;
    let (_, bcfg, docs) = resolve_branch_entities(project_dir, branch)?;

    let mut nodes = Vec::new();
    let mut edges = Vec::new();

    // Branch nodes & inheritance edges
    for br in list_branches(project_dir) {
        if let Ok(bc) = load_branch_config(project_dir, &br) {
            nodes.push(GraphNode {
                id: format!("branch:{br}"),
                kind: "branch".into(),
                label: if bc.description.is_empty() { br.clone() } else { format!("{br} ({})", bc.description) },
                domain: None,
                layers: bc.stack.clone(),
            });
            if let Some(ext) = bc.extends {
                edges.push(GraphEdge {
                    from: format!("branch:{ext}"),
                    to: format!("branch:{br}"),
                    relation: "extends".into(),
                });
            }
            if let Some(ref fork_at) = bc.fork_at {
                edges.push(GraphEdge {
                    from: fork_at.clone(),
                    to: format!("branch:{br}"),
                    relation: "fork_at".into(),
                });
            }
            if let Some(ref merge_at) = bc.merge_at {
                edges.push(GraphEdge {
                    from: format!("branch:{br}"),
                    to: merge_at.clone(),
                    relation: "merge_at".into(),
                });
            }
            for anchor in &bc.sync_anchors {
                edges.push(GraphEdge {
                    from: format!("branch:{br}"),
                    to: anchor.clone(),
                    relation: "syncs_with".into(),
                });
            }
        }
    }

    // Entity nodes
    for doc in &docs {
        let eid = format!("{}/{}", doc.domain, doc.id);
        let layers: Vec<String> = doc
            .sources
            .iter()
            .filter_map(|p| p.strip_prefix(project_dir).ok().map(|r| r.to_string_lossy().replace('\\', "/")))
            .collect();
        nodes.push(GraphNode {
            id: eid.clone(),
            kind: "entity".into(),
            label: doc.display_name.clone(),
            domain: Some(doc.domain.clone()),
            layers,
        });
        edges.push(GraphEdge {
            from: format!("branch:{branch}"),
            to: eid,
            relation: "includes".into(),
        });
    }

    // Cross-entity participation edges (events -> characters by display_name)
    let char_map: Vec<(String, String)> = docs
        .iter()
        .filter(|d| d.domain == "characters")
        .map(|d| (d.display_name.clone(), format!("characters/{}", d.id)))
        .collect();

    for doc in &docs {
        if doc.domain == "events" || doc.domain == "relations" {
            let dumped = serde_yaml::to_string(&doc.data).unwrap_or_default();
            let from_id = format!("{}/{}", doc.domain, doc.id);
            for (cname, cid) in &char_map {
                if !cname.is_empty() && dumped.contains(cname) {
                    edges.push(GraphEdge {
                        from: from_id.clone(),
                        to: cid.clone(),
                        relation: "references".into(),
                    });
                }
            }
        }
    }

    let _ = bcfg;
    Ok(GraphData {
        project: cfg.name,
        branch: branch.to_string(),
        nodes,
        edges,
    })
}
