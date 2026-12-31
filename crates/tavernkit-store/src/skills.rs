use crate::sqlite::StoreError;
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use walkdir::WalkDir;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SkillsActionKind {
    Status,
    Verify,
    Sync,
    Update,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillTargetConfig {
    pub kind: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillSourceConfig {
    pub id: String,
    pub path: String,
    #[serde(default)]
    pub remote: Option<String>,
    #[serde(default = "default_lang")]
    pub language: String,
    #[serde(default)]
    pub targets: Vec<SkillTargetConfig>,
}

fn default_lang() -> String {
    "zh-CN".into()
}

#[derive(Debug, Clone, Deserialize)]
struct WorkspaceSkillsFile {
    #[serde(default)]
    derived_root: Option<String>,
    #[serde(default)]
    skills_sources: Vec<SkillSourceConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillTargetReport {
    pub kind: String,
    pub path: String,
    pub ok: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillSourceReport {
    pub id: String,
    pub repo_dir: String,
    pub remote: Option<String>,
    pub head: String,
    pub language: String,
    pub upstream_skills: Vec<String>,
    pub targets: Vec<SkillTargetReport>,
    pub ok: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillsRunReport {
    pub action: SkillsActionKind,
    pub workspace_root: String,
    pub sources: Vec<SkillSourceReport>,
    pub ok: bool,
}

fn expand_path(raw: &str) -> PathBuf {
    let expanded = if let Some(rest) = raw.strip_prefix("~/") {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        format!("{home}/{rest}")
    } else {
        raw.to_string()
    };
    PathBuf::from(expanded)
}

fn resolve_target_path(ws_root: &Path, derived_root: &Path, raw: &str) -> PathBuf {
    if let Some(rest) = raw.strip_prefix("$DERIVED/") {
        return derived_root.join(rest);
    }
    let p = expand_path(raw);
    if p.is_absolute() {
        p
    } else {
        ws_root.join(p)
    }
}

pub fn list_skill_ids(base_dir: &Path) -> Vec<String> {
    let mut ids = BTreeSet::new();
    if let Ok(entries) = fs::read_dir(base_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() && p.join("SKILL.md").is_file() {
                if let Some(name) = p.file_name().and_then(|s| s.to_str()) {
                    ids.insert(name.to_string());
                }
            }
        }
    }
    ids.into_iter().collect()
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in WalkDir::new(src).into_iter().flatten() {
        let rel = entry.path().strip_prefix(src).unwrap_or(entry.path());
        if rel.as_os_str().is_empty() {
            continue;
        }
        let target = dst.join(rel);
        if entry.file_type().is_dir() {
            fs::create_dir_all(&target)?;
        } else if entry.file_type().is_file() {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

fn sync_native_skills_dir(repo_dir: &Path, target_dir: &Path) -> Result<(), String> {
    let src_root = repo_dir.join("skills");
    if !src_root.is_dir() {
        return Err(format!("missing skills/ directory in {}", repo_dir.display()));
    }
    fs::create_dir_all(target_dir).map_err(|e| e.to_string())?;
    for sid in list_skill_ids(&src_root) {
        let src_skill = src_root.join(&sid);
        let dst_skill = target_dir.join(&sid);
        copy_dir_recursive(&src_skill, &dst_skill).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn verify_native_skills_dir(repo_dir: &Path, target_dir: &Path) -> (bool, String) {
    if !target_dir.is_dir() {
        return (false, format!("missing dir {}", target_dir.display()));
    }
    let expected: BTreeSet<String> = list_skill_ids(&repo_dir.join("skills")).into_iter().collect();
    let installed: BTreeSet<String> = list_skill_ids(target_dir).into_iter().collect();
    let missing: Vec<_> = expected.difference(&installed).cloned().collect();
    if !missing.is_empty() {
        return (false, format!("missing skills: {}", missing.join(", ")));
    }
    (true, format!("matched={}/{}", expected.len(), expected.len()))
}

fn sync_codex_layout(repo_dir: &Path, target_dir: &Path, lang: &str) -> Result<(), String> {
    let script = repo_dir.join("scripts/install-codex-skills.py");
    if !script.is_file() {
        return sync_native_skills_dir(repo_dir, target_dir);
    }
    if let Some(parent) = target_dir.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let out = Command::new("python3")
        .arg(&script)
        .arg("--target")
        .arg(target_dir)
        .arg("--language")
        .arg(lang)
        .arg("--apply")
        .arg("--replace")
        .current_dir(repo_dir)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(())
}

fn verify_codex_layout(repo_dir: &Path, target_dir: &Path) -> (bool, String) {
    if !target_dir.is_dir() {
        return (false, format!("missing dir {}", target_dir.display()));
    }
    let script = repo_dir.join("scripts/install-codex-skills.py");
    if !script.is_file() {
        return verify_native_skills_dir(repo_dir, target_dir);
    }
    match Command::new("python3")
        .arg(&script)
        .arg("--target")
        .arg(target_dir)
        .arg("--verify")
        .current_dir(repo_dir)
        .output()
    {
        Ok(out) if out.status.success() => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&stdout) {
                let matched = v.get("matchedSkills").and_then(|x| x.as_u64()).unwrap_or(0);
                let expected = v.get("expectedSkills").and_then(|x| x.as_u64()).unwrap_or(0);
                let lang = v.get("language").and_then(|x| x.as_str()).unwrap_or("unknown");
                (true, format!("matched={matched}/{expected} lang={lang}"))
            } else {
                (true, "verified".into())
            }
        }
        Ok(out) => {
            let msg = String::from_utf8_lossy(&out.stderr);
            let fallback = String::from_utf8_lossy(&out.stdout);
            let text = if !msg.trim().is_empty() { msg.trim() } else { fallback.trim() };
            (false, text.lines().last().unwrap_or("verify failed").to_string())
        }
        Err(e) => (false, e.to_string()),
    }
}

fn sync_antigravity_plugin(
    repo_dir: &Path,
    target_dir: &Path,
    derived_root: &Path,
    lang: &str,
) -> Result<(), String> {
    let builder = repo_dir.join("scripts/build-antigravity-plugin.mjs");
    if !builder.is_file() {
        return Err(format!("missing builder script {}", builder.display()));
    }
    let ts = Local::now().format("%Y%m%d-%H%M%S").to_string();
    let stage_dir = derived_root
        .join("_workspace/skills_stage")
        .join(format!("agy-{lang}-{ts}"));
    if let Some(parent) = stage_dir.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let out = Command::new("node")
        .arg(&builder)
        .arg("--language")
        .arg(lang)
        .arg("--output-dir")
        .arg(&stage_dir)
        .current_dir(repo_dir)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    if let Some(parent) = target_dir.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    if target_dir.exists() {
        let name = target_dir
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("plugin");
        let backup_dir = derived_root
            .join("_workspace/skills_backups")
            .join(format!("{name}-{ts}"));
        if let Some(bp) = backup_dir.parent() {
            fs::create_dir_all(bp).map_err(|e| e.to_string())?;
        }
        if fs::rename(target_dir, &backup_dir).is_err() {
            copy_dir_recursive(target_dir, &backup_dir).map_err(|e| e.to_string())?;
            fs::remove_dir_all(target_dir).map_err(|e| e.to_string())?;
        }
    }
    if fs::rename(&stage_dir, target_dir).is_err() {
        copy_dir_recursive(&stage_dir, target_dir).map_err(|e| e.to_string())?;
        let _ = fs::remove_dir_all(&stage_dir);
    }
    Ok(())
}

fn verify_antigravity_plugin(repo_dir: &Path, target_dir: &Path) -> (bool, String) {
    if !target_dir.join("plugin.json").is_file() {
        return (false, format!("missing plugin.json in {}", target_dir.display()));
    }
    let expected: BTreeSet<String> = list_skill_ids(&repo_dir.join("skills")).into_iter().collect();
    let installed: BTreeSet<String> = list_skill_ids(&target_dir.join("skills")).into_iter().collect();
    let missing: Vec<_> = expected.difference(&installed).cloned().collect();
    let extra: Vec<_> = installed.difference(&expected).cloned().collect();
    if !missing.is_empty() || !extra.is_empty() {
        return (false, format!("drift missing={missing:?} extra={extra:?}"));
    }
    let has_rule = target_dir.join("rules/AGENTS.md").is_file();
    let has_agent = fs::read_dir(target_dir.join("agents"))
        .into_iter()
        .flatten()
        .flatten()
        .any(|e| e.path().extension().and_then(|s| s.to_str()) == Some("md"));
    (
        true,
        format!(
            "matched={}/{} rule={} agent={}",
            installed.len(),
            expected.len(),
            has_rule,
            has_agent
        ),
    )
}

fn sync_dsh_bundle(repo_dir: &Path, target_dir: &Path) -> Result<(), String> {
    let builder = repo_dir.join("scripts/build-dsh-plugin.mjs");
    if !builder.is_file() {
        return Err(format!("missing builder script {}", builder.display()));
    }
    fs::create_dir_all(target_dir).map_err(|e| e.to_string())?;
    let out = Command::new("node")
        .arg(&builder)
        .current_dir(repo_dir)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    let mut tgzs: Vec<PathBuf> = WalkDir::new(repo_dir.join("dist"))
        .into_iter()
        .flatten()
        .filter(|e| {
            e.file_type().is_file()
                && e.path().extension().and_then(|s| s.to_str()) == Some("tgz")
        })
        .map(|e| e.into_path())
        .collect();
    tgzs.sort();
    let latest = tgzs
        .last()
        .ok_or_else(|| format!("no .tgz produced under {}/dist", repo_dir.display()))?;
    let fname = latest
        .file_name()
        .ok_or_else(|| "invalid tgz filename".to_string())?;
    fs::copy(latest, target_dir.join(fname)).map_err(|e| e.to_string())?;
    Ok(())
}

fn verify_dsh_bundle(target_dir: &Path) -> (bool, String) {
    if !target_dir.is_dir() {
        return (false, format!("missing dir {}", target_dir.display()));
    }
    let mut tgzs: Vec<String> = fs::read_dir(target_dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if p.extension().and_then(|s| s.to_str()) == Some("tgz") {
                p.file_name().and_then(|n| n.to_str()).map(|s| s.to_string())
            } else {
                None
            }
        })
        .collect();
    tgzs.sort();
    match tgzs.last() {
        Some(name) => (true, format!("bundle={name}")),
        None => (false, format!("no .tgz in {}", target_dir.display())),
    }
}

pub fn run_skills(
    ws_root: &Path,
    action: SkillsActionKind,
    filter_id: Option<&str>,
) -> Result<SkillsRunReport, StoreError> {
    let ws_file = ws_root.join("workspace.yaml");
    if !ws_file.is_file() {
        return Err(StoreError::NotFound(format!(
            "workspace.yaml not found at {}",
            ws_file.display()
        )));
    }
    let raw = fs::read_to_string(&ws_file)?;
    let cfg: WorkspaceSkillsFile = serde_yaml::from_str(&raw)?;

    let derived_root = cfg
        .derived_root
        .as_deref()
        .map(expand_path)
        .or_else(|| std::env::var("TAVERN_DERIVED_ROOT").ok().map(PathBuf::from))
        .unwrap_or_else(|| ws_root.join(".runtime/derived"));

    let mut source_reports = Vec::new();
    let mut overall_ok = true;

    for src in cfg.skills_sources {
        if let Some(fid) = filter_id {
            if !src.id.eq_ignore_ascii_case(fid) {
                continue;
            }
        }
        let raw_path = expand_path(&src.path);
        let repo_dir = if raw_path.is_absolute() {
            raw_path
        } else {
            ws_root.join(raw_path)
        };

        if !repo_dir.is_dir() {
            overall_ok = false;
            source_reports.push(SkillSourceReport {
                id: src.id,
                repo_dir: repo_dir.display().to_string(),
                remote: src.remote,
                head: "missing".into(),
                language: src.language,
                upstream_skills: vec![],
                targets: vec![SkillTargetReport {
                    kind: "source".into(),
                    path: repo_dir.display().to_string(),
                    ok: false,
                    detail: "source directory missing".into(),
                }],
                ok: false,
            });
            continue;
        }

        if action == SkillsActionKind::Update && repo_dir.join(".git").exists() {
            let out = Command::new("git")
                .args(["-C", &repo_dir.to_string_lossy(), "pull", "--ff-only"])
                .output()
                .map_err(|e| StoreError::Cmd(e.to_string()))?;
            if !out.status.success() {
                overall_ok = false;
                source_reports.push(SkillSourceReport {
                    id: src.id,
                    repo_dir: repo_dir.display().to_string(),
                    remote: src.remote,
                    head: "pull-failed".into(),
                    language: src.language,
                    upstream_skills: list_skill_ids(&repo_dir.join("skills")),
                    targets: vec![SkillTargetReport {
                        kind: "git_pull".into(),
                        path: repo_dir.display().to_string(),
                        ok: false,
                        detail: String::from_utf8_lossy(&out.stderr).trim().to_string(),
                    }],
                    ok: false,
                });
                continue;
            }
        }

        let head = if repo_dir.join(".git").exists() {
            Command::new("git")
                .args(["-C", &repo_dir.to_string_lossy(), "rev-parse", "--short", "HEAD"])
                .output()
                .ok()
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "local".into())
        } else {
            "local".into()
        };

        let upstream_skills = list_skill_ids(&repo_dir.join("skills"));
        let mut target_reports = Vec::new();
        let mut src_ok = true;

        for tgt in &src.targets {
            let tpath = resolve_target_path(ws_root, &derived_root, &tgt.path);
            if matches!(action, SkillsActionKind::Sync | SkillsActionKind::Update) {
                let sync_res = match tgt.kind.as_str() {
                    "codex_skills" | "claude_skills" | "opencode_skills" => {
                        sync_codex_layout(&repo_dir, &tpath, &src.language)
                    }
                    "antigravity_plugin" => {
                        sync_antigravity_plugin(&repo_dir, &tpath, &derived_root, &src.language)
                    }
                    "dsh_bundle" => sync_dsh_bundle(&repo_dir, &tpath),
                    "dir_copy" => sync_native_skills_dir(&repo_dir, &tpath),
                    other => Err(format!("unknown target kind '{other}'")),
                };
                if let Err(err) = sync_res {
                    src_ok = false;
                    target_reports.push(SkillTargetReport {
                        kind: tgt.kind.clone(),
                        path: tpath.display().to_string(),
                        ok: false,
                        detail: format!("sync failed: {err}"),
                    });
                    continue;
                }
            }

            let (ok, detail) = match tgt.kind.as_str() {
                "codex_skills" | "claude_skills" | "opencode_skills" => {
                    verify_codex_layout(&repo_dir, &tpath)
                }
                "antigravity_plugin" => verify_antigravity_plugin(&repo_dir, &tpath),
                "dsh_bundle" => verify_dsh_bundle(&tpath),
                "dir_copy" => verify_native_skills_dir(&repo_dir, &tpath),
                other => (false, format!("unknown target kind '{other}'")),
            };
            if !ok {
                src_ok = false;
            }
            target_reports.push(SkillTargetReport {
                kind: tgt.kind.clone(),
                path: tpath.display().to_string(),
                ok,
                detail,
            });
        }

        if !src_ok {
            overall_ok = false;
        }
        source_reports.push(SkillSourceReport {
            id: src.id,
            repo_dir: repo_dir.display().to_string(),
            remote: src.remote,
            head,
            language: src.language,
            upstream_skills,
            targets: target_reports,
            ok: src_ok,
        });
    }

    Ok(SkillsRunReport {
        action,
        workspace_root: ws_root.display().to_string(),
        sources: source_reports,
        ok: overall_ok,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_generic_skills_sync_and_verify() {
        let dir = tempdir().unwrap();
        let ws = dir.path().join("ws");
        let repo = dir.path().join("my-skill-pack");
        fs::create_dir_all(repo.join("skills/alpha")).unwrap();
        fs::write(repo.join("skills/alpha/SKILL.md"), "# Alpha skill\n").unwrap();
        fs::create_dir_all(&ws).unwrap();

        let ws_yaml = format!(
            "workspace: test\nskills_sources:\n  - id: demo\n    path: {}\n    language: zh-CN\n    targets:\n      - kind: codex_skills\n        path: .agents/skills\n      - kind: dir_copy\n        path: .custom/skills\n",
            repo.display()
        );
        fs::write(ws.join("workspace.yaml"), ws_yaml).unwrap();

        let sync_rep = run_skills(&ws, SkillsActionKind::Sync, None).unwrap();
        assert!(sync_rep.ok, "sync report: {sync_rep:?}");
        assert_eq!(sync_rep.sources.len(), 1);
        assert_eq!(sync_rep.sources[0].upstream_skills, vec!["alpha"]);
        assert!(ws.join(".agents/skills/alpha/SKILL.md").is_file());
        assert!(ws.join(".custom/skills/alpha/SKILL.md").is_file());

        let ver_rep = run_skills(&ws, SkillsActionKind::Verify, Some("demo")).unwrap();
        assert!(ver_rep.ok);
    }
}
