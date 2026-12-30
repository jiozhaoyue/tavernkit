use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::Path;
use tavernkit_core::{merge::flatten_yaml_to_prose, resolve_branch_entities};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("SQLite error: {0}")]
    Sql(#[from] rusqlite::Error),
    #[error("Core error: {0}")]
    Core(#[from] tavernkit_core::merge::CoreError),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("YAML error: {0}")]
    Yaml(#[from] serde_yaml::Error),
    #[error("Command error: {0}")]
    Cmd(String),
    #[error("Forbidden: {0}")]
    Forbidden(String),
    #[error("Conflict: {0}")]
    Conflict(String),
    #[error("Not found: {0}")]
    NotFound(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHit {
    pub project: String,
    pub branch: String,
    pub domain: String,
    pub entity_id: String,
    pub display_name: String,
    pub snippet: String,
}

pub struct IndexStore {
    conn: Connection,
}

impl IndexStore {
    pub fn open(db_path: &Path) -> Result<Self, StoreError> {
        if let Some(p) = db_path.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        let conn = Connection::open(db_path)?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS entities_idx (
                project TEXT NOT NULL,
                branch TEXT NOT NULL,
                domain TEXT NOT NULL,
                entity_id TEXT NOT NULL,
                display_name TEXT NOT NULL,
                body TEXT NOT NULL,
                PRIMARY KEY (project, branch, domain, entity_id)
            );
            CREATE VIRTUAL TABLE IF NOT EXISTS entities_fts USING fts5(
                project, branch, domain, entity_id, display_name, body
            );
            ",
        )?;
        Ok(Self { conn })
    }

    pub fn rebuild_branch(&mut self, project_dir: &Path, branch: &str) -> Result<usize, StoreError> {
        let (cfg, _, docs) = resolve_branch_entities(project_dir, branch)?;
        let tx = self.conn.transaction()?;
        tx.execute(
            "DELETE FROM entities_idx WHERE project = ?1 AND branch = ?2",
            params![cfg.name, branch],
        )?;
        tx.execute(
            "DELETE FROM entities_fts WHERE project = ?1 AND branch = ?2",
            params![cfg.name, branch],
        )?;
        for doc in &docs {
            let body = flatten_yaml_to_prose(&doc.data, 0);
            tx.execute(
                "INSERT INTO entities_idx (project, branch, domain, entity_id, display_name, body) VALUES (?1,?2,?3,?4,?5,?6)",
                params![cfg.name, branch, doc.domain, doc.id, doc.display_name, body],
            )?;
            tx.execute(
                "INSERT INTO entities_fts (project, branch, domain, entity_id, display_name, body) VALUES (?1,?2,?3,?4,?5,?6)",
                params![cfg.name, branch, doc.domain, doc.id, doc.display_name, body],
            )?;
        }
        tx.commit()?;
        Ok(docs.len())
    }

    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<SearchHit>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT project, branch, domain, entity_id, display_name, snippet(entities_fts, 5, '[', ']', '...', 24)
             FROM entities_fts WHERE entities_fts MATCH ?1 LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![query, limit as i64], |r| {
            Ok(SearchHit {
                project: r.get(0)?,
                branch: r.get(1)?,
                domain: r.get(2)?,
                entity_id: r.get(3)?,
                display_name: r.get(4)?,
                snippet: r.get(5)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }
}
