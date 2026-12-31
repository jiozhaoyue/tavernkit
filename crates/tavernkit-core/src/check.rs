use crate::merge::{discover_entity_dirs, list_branches, load_project_config, load_yaml_file, resolve_branch_entities, CoreError};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckIssue {
    pub severity: Severity,
    pub gate: String,
    pub path: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckReport {
    pub project: String,
    pub entity_count: usize,
    pub branch_count: usize,
    pub errors: usize,
    pub warnings: usize,
    pub issues: Vec<CheckIssue>,
}

pub fn check_project(project_dir: &Path) -> Result<CheckReport, CoreError> {
    let cfg = load_project_config(project_dir)?;
    let entities = discover_entity_dirs(project_dir, &cfg.domains);
    let branches = list_branches(project_dir);
    let mut issues = Vec::new();

    // Pre-compile forbidden terms
    let mut compiled_regexes: Vec<(Regex, String)> = Vec::new();
    let mut literals: Vec<(String, String)> = Vec::new();
    for ft in &cfg.forbidden_terms {
        if let Some(ref pat) = ft.pattern {
            literals.push((pat.clone(), ft.reason.clone()));
        }
        if let Some(ref rx) = ft.regex {
            if let Ok(re) = Regex::new(rx) {
                compiled_regexes.push((re, ft.reason.clone()));
            }
        }
    }

    let allow_user_base: BTreeSet<String> = cfg.governance.allow_user_in_base.iter().cloned().collect();

    // 1. Validate every YAML file under entities/
    for (dom, id, dir) in &entities {
        let full_id = format!("{dom}/{id}");
        for entry in walkdir::WalkDir::new(dir).into_iter().flatten() {
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str()) != Some("yaml") {
                continue;
            }
            let rel = p
                .strip_prefix(project_dir)
                .unwrap_or(p)
                .to_string_lossy()
                .replace('\\', "/");
            if let Err(e) = load_yaml_file(p) {
                issues.push(CheckIssue {
                    severity: Severity::Error,
                    gate: "yaml_syntax".into(),
                    path: rel,
                    message: e.to_string(),
                });
                continue;
            }
            let raw = fs::read_to_string(p).unwrap_or_default();

            // Gate: canon base.yaml must not contain {{user}}
            if p.file_name().and_then(|n| n.to_str()) == Some("base.yaml")
                && cfg.governance.canon_base_forbid_user
                && !allow_user_base.contains(&full_id)
            {
                if raw.contains("{{user}}") {
                    issues.push(CheckIssue {
                        severity: Severity::Error,
                        gate: "canon_base_no_user".into(),
                        path: rel.clone(),
                        message: format!("Pure canon base.yaml contains {{{{user}}}} in {full_id}; move user overlay to layers/au_main.yaml"),
                    });
                }
            }

            // Gate: forbidden names
            for fnm in &cfg.forbidden_names {
                if !fnm.is_empty() && raw.contains(fnm) {
                    issues.push(CheckIssue {
                        severity: Severity::Error,
                        gate: "forbidden_name".into(),
                        path: rel.clone(),
                        message: format!("Contains forbidden name '{fnm}'"),
                    });
                }
            }

            // Gate: forbidden terms
            for (pat, reason) in &literals {
                if raw.contains(pat) {
                    issues.push(CheckIssue {
                        severity: Severity::Error,
                        gate: "forbidden_term".into(),
                        path: rel.clone(),
                        message: format!("Matches forbidden term '{pat}': {reason}"),
                    });
                }
            }
            for (re, reason) in &compiled_regexes {
                if let Some(m) = re.find(&raw) {
                    issues.push(CheckIssue {
                        severity: Severity::Error,
                        gate: "forbidden_regex".into(),
                        path: rel.clone(),
                        message: format!("Matches forbidden pattern '{}': {reason}", m.as_str()),
                    });
                }
            }
        }
    }

    // 2. Branch resolution & SFW/NSFW leak check
    for br in &branches {
        let is_nsfw_branch = br.contains("nsfw");
        match resolve_branch_entities(project_dir, br) {
            Ok((_, _, docs)) => {
                if !is_nsfw_branch && !cfg.isolation.leak_keywords.is_empty() {
                    for doc in &docs {
                        let dumped = serde_yaml::to_string(&doc.data).unwrap_or_default();
                        for kw in &cfg.isolation.leak_keywords {
                            if dumped.contains(kw) {
                                issues.push(CheckIssue {
                                    severity: Severity::Error,
                                    gate: "sfw_isolation".into(),
                                    path: format!("branch:{br} -> {}/{}", doc.domain, doc.id),
                                    message: format!("SFW branch leaks NSFW keyword '{kw}'"),
                                });
                            }
                        }
                    }
                }
            }
            Err(e) => {
                issues.push(CheckIssue {
                    severity: Severity::Error,
                    gate: "branch_resolve".into(),
                    path: format!("branches/{br}.yaml"),
                    message: e.to_string(),
                });
            }
        }
    }

    // 3. Fine-grained lock ledger verification (TK-LOCK-001)
    if let Ok(violations) = crate::locks::verify_locks(project_dir) {
        for v in violations {
            issues.push(CheckIssue {
                severity: Severity::Error,
                gate: "lock_guard".into(),
                path: format!("{} [{}]", v.file, v.selector),
                message: format!("[{}] {}", v.id, v.message),
            });
        }
    }

    let errors = issues.iter().filter(|i| i.severity == Severity::Error).count();
    let warnings = issues.iter().filter(|i| i.severity == Severity::Warning).count();

    Ok(CheckReport {
        project: cfg.name,
        entity_count: entities.len(),
        branch_count: branches.len(),
        errors,
        warnings,
        issues,
    })
}
