use crate::merge::CoreError;
use regex::Regex;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TriageVerdict {
    MangaExisting,
    MangaNew,
    TvDelta,
    UnknownPending,
}

#[derive(Debug, Clone, Serialize)]
pub struct TriageItem {
    pub source_file: String,
    pub line: usize,
    pub entity_hint: Option<String>,
    pub src_tag: Option<String>,
    pub origin_tag: Option<String>,
    pub text: String,
    pub verdict: TriageVerdict,
    pub matched_manga_files: Vec<String>,
    pub recommendation: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TriageReport {
    pub project: String,
    pub scanned_files: Vec<String>,
    pub total_items: usize,
    pub items: Vec<TriageItem>,
}

fn collect_note_files(project_dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let qn = project_dir.join("QUICK_NOTES.md");
    if qn.exists() {
        files.push(qn);
    }
    let notes_dir = project_dir.join("notes");
    if notes_dir.is_dir() {
        if let Ok(rd) = fs::read_dir(&notes_dir) {
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().and_then(|s| s.to_str()) == Some("md") {
                    files.push(p);
                }
            }
        }
    }
    files.sort();
    files
}

fn load_manga_corpus(project_dir: &Path) -> Vec<(String, String)> {
    let mut corpus = Vec::new();
    let entities = project_dir.join("entities");
    if !entities.is_dir() {
        return corpus;
    }
    for entry in WalkDir::new(&entities).into_iter().flatten() {
        if !entry.file_type().is_file() {
            continue;
        }
        let p = entry.path();
        if p.extension().and_then(|s| s.to_str()) != Some("yaml") {
            continue;
        }
        let rel = p
            .strip_prefix(project_dir)
            .unwrap_or(p)
            .to_string_lossy()
            .replace('\\', "/");
        // Treat base.yaml and *manga* layers as upstream canon/manga corpus
        let fname = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if fname == "base.yaml" || rel.contains("manga") {
            if let Ok(body) = fs::read_to_string(p) {
                corpus.push((rel, body));
            }
        }
    }
    corpus
}

fn extract_keywords(text: &str) -> Vec<String> {
    let cleaned = Regex::new(r"@[A-Za-z0-9_.\-]+|#[A-Za-z0-9_:?\-]+")
        .unwrap()
        .replace_all(text, " ");
    cleaned
        .split(|c: char| c.is_whitespace() || "，。、；：！？（）()[]「」『』".contains(c))
        .map(|s| s.trim())
        .filter(|s| s.chars().count() >= 3)
        .take(5)
        .map(|s| s.to_string())
        .collect()
}

pub fn triage_notes(project_dir: &Path) -> Result<TriageReport, CoreError> {
    let note_files = collect_note_files(project_dir);
    let manga_corpus = load_manga_corpus(project_dir);

    let item_re = Regex::new(r"^\s*-\s*\[\s\]\s*(.+)$").unwrap();
    let entity_re = Regex::new(r"@([A-Za-z0-9_.\-]+)").unwrap();
    let src_re = Regex::new(r"#src:([A-Za-z0-9_:.\-]+)").unwrap();
    let origin_re = Regex::new(r"#origin:([A-Za-z0-9_:?\-]+)").unwrap();

    let mut items = Vec::new();
    let mut scanned = Vec::new();

    for nf in &note_files {
        let rel = nf
            .strip_prefix(project_dir)
            .unwrap_or(nf)
            .to_string_lossy()
            .replace('\\', "/");
        scanned.push(rel.clone());
        let raw = fs::read_to_string(nf).map_err(|e| CoreError::Io(nf.clone(), e))?;
        for (idx, line) in raw.lines().enumerate() {
            let Some(cap) = item_re.captures(line) else {
                continue;
            };
            let body = cap[1].trim().to_string();
            let src_tag = src_re.captures(&body).map(|c| c[1].to_string());
            let origin_tag = origin_re.captures(&body).map(|c| c[1].to_string());
            if src_tag.is_none() && origin_tag.is_none() {
                continue;
            }
            let entity_hint = entity_re.captures(&body).map(|c| c[1].to_string());
            let keywords = extract_keywords(&body);

            let mut matched = Vec::new();
            for (m_rel, m_body) in &manga_corpus {
                if let Some(ref ent) = entity_hint {
                    if !m_rel.contains(ent) {
                        continue;
                    }
                }
                if keywords.iter().any(|kw| m_body.contains(kw)) {
                    matched.push(m_rel.clone());
                }
            }

            let origin_l = origin_tag.as_deref().unwrap_or("").to_lowercase();
            let (verdict, recommendation) = if origin_l.starts_with("tv") {
                (
                    TriageVerdict::TvDelta,
                    "Write incremental delta ($append/$remove/$replace) to media_tv layer".into(),
                )
            } else if !matched.is_empty() {
                (
                    TriageVerdict::MangaExisting,
                    "Already present in manga/base layer; append provenance tag and only add media_tv if anime differs".into(),
                )
            } else if origin_l.starts_with("manga") {
                (
                    TriageVerdict::MangaNew,
                    "Land in media_manga layer first (upstream-first), then overlay media_tv only for anime-specific deltas".into(),
                )
            } else {
                (
                    TriageVerdict::UnknownPending,
                    "Keep in pending queue until manga/anime origin is verified".into(),
                )
            };

            items.push(TriageItem {
                source_file: rel.clone(),
                line: idx + 1,
                entity_hint,
                src_tag,
                origin_tag,
                text: body,
                verdict,
                matched_manga_files: matched,
                recommendation,
            });
        }
    }

    Ok(TriageReport {
        project: project_dir
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "project".into()),
        scanned_files: scanned,
        total_items: items.len(),
        items,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_triage_classifies_manga_and_tv_notes() {
        let dir = tempdir().unwrap();
        fs::create_dir_all(dir.path().join("entities/characters/gotoh_hitori")).unwrap();
        fs::write(
            dir.path().join("entities/characters/gotoh_hitori/base.yaml"),
            "角色标识:\n  全名: 示例角色甲\n背景: 吉他英雄账号细节\n",
        )
        .unwrap();
        fs::write(
            dir.path().join("QUICK_NOTES.md"),
            "- [ ] `@gotoh_hitori` `#src:tv:ep04` `#origin:manga?` 吉他英雄账号细节\n\
             - [ ] `@gotoh_hitori` `#src:tv:ep08` `#origin:tv_only` 演出前后台加戏\n\
             - [ ] `@gotoh_hitori` `#src:tv:ep05` `#origin:unknown` 待核实台词\n",
        )
        .unwrap();

        let rep = triage_notes(dir.path()).unwrap();
        assert_eq!(rep.total_items, 3);
        assert_eq!(rep.items[0].verdict, TriageVerdict::MangaExisting);
        assert_eq!(rep.items[1].verdict, TriageVerdict::TvDelta);
        assert_eq!(rep.items[2].verdict, TriageVerdict::UnknownPending);
    }
}
