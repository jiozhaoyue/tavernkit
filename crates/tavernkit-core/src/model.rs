use serde::{Deserialize, Serialize};
use serde_yaml::Value as YamlValue;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectConfig {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub universe: Option<String>,
    #[serde(default)]
    pub shared_root: Option<String>,
    #[serde(default)]
    pub domains: Vec<String>,
    #[serde(default)]
    pub forbidden_names: Vec<String>,
    #[serde(default)]
    pub forbidden_terms: Vec<ForbiddenTerm>,
    #[serde(default)]
    pub isolation: IsolationConfig,
    #[serde(default)]
    pub governance: GovernanceConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ForbiddenTerm {
    #[serde(default)]
    pub pattern: Option<String>,
    #[serde(default)]
    pub regex: Option<String>,
    #[serde(default)]
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct IsolationConfig {
    #[serde(default)]
    pub scope_value: Option<String>,
    #[serde(default)]
    pub nsfw_keys: Vec<String>,
    #[serde(default)]
    pub leak_keywords: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GovernanceConfig {
    #[serde(default = "default_true")]
    pub canon_base_forbid_user: bool,
    #[serde(default)]
    pub allow_user_in_base: Vec<String>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BranchConfig {
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub extends: Option<String>,
    #[serde(default)]
    pub stack: Vec<String>,
    #[serde(default)]
    pub exclude_entities: Vec<String>,
    #[serde(default)]
    pub external_roots: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityDoc {
    pub domain: String,
    pub id: String,
    pub display_name: String,
    pub data: YamlValue,
    pub sources: Vec<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldInfoEntry {
    pub uid: usize,
    pub key: Vec<String>,
    pub keysecondary: Vec<String>,
    pub comment: String,
    pub content: String,
    pub constant: bool,
    pub selective: bool,
    pub order: usize,
    pub position: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depth: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<usize>,
    pub disable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldInfoBook {
    pub name: String,
    pub entries: BTreeMap<String, WorldInfoEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildManifest {
    pub project: String,
    pub branch: String,
    pub built_at: String,
    pub stack: Vec<String>,
    pub entity_count: usize,
    pub artifacts: BTreeMap<String, String>,
}
