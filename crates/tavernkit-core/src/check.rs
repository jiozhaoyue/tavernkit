use crate::build::{compile_branch_entries, CompileMode};
use crate::merge::{discover_entity_dirs, list_branches, load_project_config, load_yaml_file, resolve_branch_entities, CoreError};
use crate::model::WorldInfoEntry;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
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

    // 2. Branch resolution, SFW/NSFW leak check, and recursion health diagnostics (TAV-22)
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
                if let Ok((entries, _)) = compile_branch_entries(&docs, CompileMode::Layered) {
                    issues.extend(check_recursion_health(br, &entries));
                }
                issues.extend(check_composition_axioms(br, &docs));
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

const RECURSION_FANOUT_WARN_THRESHOLD: usize = 5;
const RECURSION_DEPTH_WARN_THRESHOLD: usize = 4;

fn get_card_strings(card: &serde_yaml::Value, keys: &[&str]) -> Vec<String> {
    for k in keys {
        if let Some(arr) = card.get(*k).and_then(|v| v.as_sequence()) {
            return arr
                .iter()
                .filter_map(|x| x.as_str().map(|s| s.trim().to_string()))
                .filter(|s| !s.is_empty())
                .collect();
        }
    }
    Vec::new()
}

fn get_card_str<'a>(card: &'a serde_yaml::Value, keys: &[&str]) -> Option<&'a str> {
    for k in keys {
        if let Some(s) = card.get(*k).and_then(|v| v.as_str()) {
            let trimmed = s.trim();
            if !trimmed.is_empty() {
                return Some(trimmed);
            }
        }
    }
    None
}

fn get_card_i64(card: &serde_yaml::Value, keys: &[&str]) -> Option<i64> {
    for k in keys {
        if let Some(n) = card.get(*k).and_then(|v| v.as_i64()) {
            return Some(n);
        }
    }
    None
}

/// Validates generic property cards against the 5 constant composition axioms (`TK-CORE-007`):
/// 1. exclusive slot collision without priority separation,
/// 2. missing prerequisite/reach reference,
/// 3. support conservation drop (releasing a required support slot),
/// 4. priority ladder range (0..=100),
/// 5. multi-actor position/free-hand declarations for >=3 actors.
pub fn check_composition_axioms(
    branch: &str,
    docs: &[crate::model::EntityDoc],
) -> Vec<CheckIssue> {
    let mut issues = Vec::new();
    let entity_ids: BTreeSet<String> = docs.iter().map(|d| d.id.clone()).collect();
    let full_ids: BTreeSet<String> = docs.iter().map(|d| format!("{}/{}", d.domain, d.id)).collect();

    struct CardInfo {
        owner: String,
        group: String,
        priority: Option<i64>,
        slots: Vec<String>,
    }

    let mut cards: Vec<CardInfo> = Vec::new();

    for doc in docs {
        let card = match doc.data.get("property_card").or_else(|| doc.data.get("属性卡")) {
            Some(c) if c.is_mapping() => c,
            _ => continue,
        };
        let owner = format!("{}/{}", doc.domain, doc.id);
        let group = get_card_str(card, &["exclusive_group", "互斥组", "group", "组别"])
            .unwrap_or("default")
            .to_string();
        let priority = get_card_i64(card, &["priority", "优先级"]);
        let slots = get_card_strings(card, &["occupied_slots", "占用槽位"]);
        let support = get_card_strings(card, &["requires_support", "支撑来源"]);
        let releases = get_card_strings(card, &["releases_slots", "释放槽位"]);
        let requires = get_card_strings(card, &["requires", "前提动作"]);
        let actors = get_card_strings(card, &["actors", "多角色"]);

        // Axiom 4: priority range
        if let Some(p) = priority {
            if !(0..=100).contains(&p) {
                issues.push(CheckIssue {
                    severity: Severity::Warning,
                    gate: "axiom_priority_range".into(),
                    path: format!("branch:{branch} -> {owner}"),
                    message: format!("Property card priority {p} is outside ladder 0..=100"),
                });
            }
        }

        // Axiom 3: support conservation
        for rel in &releases {
            if support.iter().any(|s| s == rel) {
                issues.push(CheckIssue {
                    severity: Severity::Warning,
                    gate: "axiom_support_drop".into(),
                    path: format!("branch:{branch} -> {owner}"),
                    message: format!("Card releases slot '{rel}' while still declaring it in requires_support"),
                });
            }
        }

        // Axiom 2: reach/prerequisite target exists
        for req in &requires {
            if !entity_ids.contains(req) && !full_ids.contains(req) {
                issues.push(CheckIssue {
                    severity: Severity::Warning,
                    gate: "axiom_reach_missing".into(),
                    path: format!("branch:{branch} -> {owner}"),
                    message: format!("Property card prerequisite '{req}' not found in branch '{branch}'"),
                });
            }
        }

        // Axiom 5: >=3 actors must declare positions or free hands
        if actors.len() >= 3 {
            let has_pos = card.get("positions").or_else(|| card.get("站位")).is_some();
            let has_free = card.get("free_hands").or_else(|| card.get("空闲手")).is_some();
            if !has_pos && !has_free {
                issues.push(CheckIssue {
                    severity: Severity::Warning,
                    gate: "axiom_actor_positions".into(),
                    path: format!("branch:{branch} -> {owner}"),
                    message: format!("Card involves {} actors without declaring positions or free_hands", actors.len()),
                });
            }
        }

        cards.push(CardInfo { owner, group, priority, slots });
    }

    // Axiom 1: resource slot collision within the same exclusive group when priority ties
    let mut slot_owners: BTreeMap<(String, String), Vec<(String, Option<i64>)>> = BTreeMap::new();
    for c in &cards {
        for s in &c.slots {
            slot_owners
                .entry((c.group.clone(), s.clone()))
                .or_default()
                .push((c.owner.clone(), c.priority));
        }
    }
    for ((group, slot), owners) in slot_owners {
        if owners.len() < 2 {
            continue;
        }
        let distinct_priorities: BTreeSet<Option<i64>> = owners.iter().map(|(_, p)| *p).collect();
        if distinct_priorities.len() == 1 {
            let names: Vec<String> = owners.iter().map(|(o, _)| o.clone()).collect();
            issues.push(CheckIssue {
                severity: Severity::Warning,
                gate: "axiom_slot_conflict".into(),
                path: format!("branch:{branch} -> group:{group}"),
                message: format!(
                    "Slot '{slot}' collides across [{}] with identical priority {:?}",
                    names.join(", "),
                    owners[0].1
                ),
            });
        }
    }

    issues
}

fn entry_matches_content(source: &WorldInfoEntry, target: &WorldInfoEntry) -> bool {
    target.key.iter().any(|k| {
        let kw = k.trim();
        kw.chars().count() >= 2 && source.content.contains(kw)
    })
}

/// Official SillyTavern recursion health diagnostics:
/// detects dead contradictions, unreachable delayed entries, cycles, fan-out explosions, and deep chains.
pub fn check_recursion_health(
    branch: &str,
    entries: &BTreeMap<String, WorldInfoEntry>,
) -> Vec<CheckIssue> {
    let mut issues = Vec::new();
    let list: Vec<&WorldInfoEntry> = entries.values().filter(|e| !e.disable).collect();

    // 1. Dead-entry contradiction & ST 1.19.0 field traps
    for e in &list {
        if e.delay_until_recursion.is_some() && e.exclude_recursion {
            issues.push(CheckIssue {
                severity: Severity::Warning,
                gate: "recursion_dead_entry".into(),
                path: format!("branch:{branch} -> {}", e.comment),
                message: "delayUntilRecursion and excludeRecursion=true conflict: entry skips primary scan and blocks recursive activation".into(),
            });
        }
        if !e.keysecondary.is_empty() && !e.selective {
            issues.push(CheckIssue {
                severity: Severity::Warning,
                gate: "secondary_keys_ignored".into(),
                path: format!("branch:{branch} -> {}", e.comment),
                message: "keysecondary is set while selective=false: SillyTavern ignores secondary keys completely".into(),
            });
        }
        if let Some(logic) = e.selective_logic {
            if logic > 3 {
                issues.push(CheckIssue {
                    severity: Severity::Warning,
                    gate: "invalid_selective_logic".into(),
                    path: format!("branch:{branch} -> {}", e.comment),
                    message: format!(
                        "selectiveLogic={logic} is outside official range 0..=3 (0=AND_ANY, 1=NOT_ALL, 2=NOT_ANY, 3=AND_ALL)"
                    ),
                });
            }
        }
    }

    // Build directed recursion graph: source -> targets it can wake
    let mut adj: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let mut in_deg: BTreeMap<usize, usize> = BTreeMap::new();
    let mut by_uid: BTreeMap<usize, &WorldInfoEntry> = BTreeMap::new();
    for e in &list {
        by_uid.insert(e.uid, *e);
        adj.entry(e.uid).or_default();
        in_deg.entry(e.uid).or_default();
    }

    for src in &list {
        if src.prevent_recursion {
            continue;
        }
        for dst in &list {
            if src.uid == dst.uid || dst.exclude_recursion {
                continue;
            }
            if entry_matches_content(src, dst) {
                adj.entry(src.uid).or_default().push(dst.uid);
                *in_deg.entry(dst.uid).or_default() += 1;
            }
        }
    }

    // 2. Unreachable delayed entries
    for e in &list {
        if e.delay_until_recursion.is_some()
            && !e.exclude_recursion
            && !e.constant
            && in_deg.get(&e.uid).copied().unwrap_or(0) == 0
        {
            issues.push(CheckIssue {
                severity: Severity::Warning,
                gate: "recursion_unreachable_delay".into(),
                path: format!("branch:{branch} -> {}", e.comment),
                message: "Entry uses delayUntilRecursion, but no active non-preventRecursion entry mentions its keywords".into(),
            });
        }
    }

    // 3. Fan-out explosion check
    for e in &list {
        let out = adj.get(&e.uid).map(|v| v.len()).unwrap_or(0);
        if out >= RECURSION_FANOUT_WARN_THRESHOLD {
            issues.push(CheckIssue {
                severity: Severity::Warning,
                gate: "recursion_fanout".into(),
                path: format!("branch:{branch} -> {}", e.comment),
                message: format!(
                    "Entry can recursively trigger {out} other entries in one hop (threshold {RECURSION_FANOUT_WARN_THRESHOLD}); review broad keywords or set preventRecursion"
                ),
            });
        }
    }

    // 4. Cycle detection (DFS coloring, report each back-edge once)
    let mut color: BTreeMap<usize, u8> = BTreeMap::new(); // 0=white, 1=gray, 2=black
    let mut reported_cycles: BTreeSet<(usize, usize)> = BTreeSet::new();

    fn dfs_cycle(
        u: usize,
        adj: &BTreeMap<usize, Vec<usize>>,
        color: &mut BTreeMap<usize, u8>,
        reported: &mut BTreeSet<(usize, usize)>,
        by_uid: &BTreeMap<usize, &WorldInfoEntry>,
        branch: &str,
        issues: &mut Vec<CheckIssue>,
    ) {
        color.insert(u, 1);
        if let Some(nexts) = adj.get(&u) {
            for &v in nexts {
                match color.get(&v).copied().unwrap_or(0) {
                    1 => {
                        let key = if u < v { (u, v) } else { (v, u) };
                        if reported.insert(key) {
                            let ul = by_uid.get(&u).map(|e| e.comment.as_str()).unwrap_or("?");
                            let vl = by_uid.get(&v).map(|e| e.comment.as_str()).unwrap_or("?");
                            issues.push(CheckIssue {
                                severity: Severity::Warning,
                                gate: "recursion_cycle".into(),
                                path: format!("branch:{branch} -> {ul} <-> {vl}"),
                                message: format!(
                                    "Recursive keyword cycle detected between '{ul}' and '{vl}'; consider preventRecursion/excludeRecursion or narrower keywords"
                                ),
                            });
                        }
                    }
                    0 => dfs_cycle(v, adj, color, reported, by_uid, branch, issues),
                    _ => {}
                }
            }
        }
        color.insert(u, 2);
    }

    for e in &list {
        if color.get(&e.uid).copied().unwrap_or(0) == 0 {
            dfs_cycle(
                e.uid,
                &adj,
                &mut color,
                &mut reported_cycles,
                &by_uid,
                branch,
                &mut issues,
            );
        }
    }

    // 5. Chain depth warning (longest simple path bounded by threshold+1)
    let mut best_depth = 0usize;
    let mut deepest_start = None;
    for e in &list {
        let mut stack: Vec<(usize, usize, BTreeSet<usize>)> =
            vec![(e.uid, 1, BTreeSet::from([e.uid]))];
        while let Some((cur, depth, visited)) = stack.pop() {
            if depth > best_depth {
                best_depth = depth;
                deepest_start = Some(e.uid);
            }
            if depth > RECURSION_DEPTH_WARN_THRESHOLD {
                break;
            }
            if let Some(nexts) = adj.get(&cur) {
                for &nxt in nexts {
                    if !visited.contains(&nxt) {
                        let mut nv = visited.clone();
                        nv.insert(nxt);
                        stack.push((nxt, depth + 1, nv));
                    }
                }
            }
        }
        if best_depth > RECURSION_DEPTH_WARN_THRESHOLD {
            break;
        }
    }
    if best_depth >= RECURSION_DEPTH_WARN_THRESHOLD {
        let start_label = deepest_start
            .and_then(|id| by_uid.get(&id))
            .map(|e| e.comment.as_str())
            .unwrap_or("?");
        issues.push(CheckIssue {
            severity: Severity::Warning,
            gate: "recursion_deep_chain".into(),
            path: format!("branch:{branch} -> {start_label}"),
            message: format!(
                "Recursion chain reaches depth {best_depth} (threshold {RECURSION_DEPTH_WARN_THRESHOLD}); may exceed SillyTavern Max Recursion Steps or pull unintended lore"
            ),
        });
    }

    issues
}

#[cfg(test)]
mod recursion_health_tests {
    use super::*;

    fn mk_entry(
        uid: usize,
        comment: &str,
        key: Vec<&str>,
        content: &str,
        exclude: bool,
        prevent: bool,
        delay: Option<usize>,
    ) -> WorldInfoEntry {
        WorldInfoEntry {
            uid,
            key: key.into_iter().map(String::from).collect(),
            keysecondary: Vec::new(),
            comment: comment.into(),
            content: content.into(),
            constant: false,
            selective: true,
            order: 100 + uid,
            position: 0,
            depth: None,
            role: None,
            disable: false,
            exclude_recursion: exclude,
            prevent_recursion: prevent,
            delay_until_recursion: delay,
            ignore_budget: false,
            selective_logic: None,
            scan_depth: None,
            match_whole_words: None,
            case_sensitive: None,
            group: None,
            outlet_name: None,
            character_filter: None,
        }
    }

    #[test]
    fn detects_dead_entry_cycle_fanout_and_deep_chain() {
        let mut entries = BTreeMap::new();
        entries.insert(
            "0".into(),
            mk_entry(0, "dead", vec!["死条"], "内容", true, false, Some(1)),
        );
        entries.insert(
            "1".into(),
            mk_entry(1, "orphan_delay", vec!["孤岛延迟"], "内容", false, false, Some(1)),
        );
        entries.insert(
            "2".into(),
            mk_entry(2, "cyc_a", vec!["节点甲"], "提到节点乙", false, false, None),
        );
        entries.insert(
            "3".into(),
            mk_entry(3, "cyc_b", vec!["节点乙"], "回到节点甲", false, false, None),
        );
        entries.insert(
            "4".into(),
            mk_entry(
                4,
                "hub",
                vec!["总枢"],
                "项目一 项目二 项目三 项目四 项目五",
                false,
                false,
                None,
            ),
        );
        for i in 0..5 {
            let kw = match i {
                0 => "项目一",
                1 => "项目二",
                2 => "项目三",
                3 => "项目四",
                _ => "项目五",
            };
            entries.insert(
                (5 + i).to_string(),
                mk_entry(5 + i, &format!("leaf_{i}"), vec![kw], "叶子", false, true, None),
            );
        }

        let issues = check_recursion_health("main", &entries);
        let gates: BTreeSet<&str> = issues.iter().map(|i| i.gate.as_str()).collect();
        assert!(gates.contains("recursion_dead_entry"));
        assert!(gates.contains("recursion_unreachable_delay"));
        assert!(gates.contains("recursion_cycle"));
        assert!(gates.contains("recursion_fanout"));
    }

    #[test]
    fn detects_deep_chain_and_respects_prevent_recursion() {
        let mut entries = BTreeMap::new();
        entries.insert("0".into(), mk_entry(0, "c0", vec!["零层"], "包含一层", false, false, None));
        entries.insert("1".into(), mk_entry(1, "c1", vec!["一层"], "包含二层", false, false, None));
        entries.insert("2".into(), mk_entry(2, "c2", vec!["二层"], "包含三层", false, false, None));
        entries.insert("3".into(), mk_entry(3, "c3", vec!["三层"], "终点", false, false, None));
        let issues = check_recursion_health("main", &entries);
        assert!(issues.iter().any(|i| i.gate == "recursion_deep_chain"));

        // Cutting recursion at c1 clears deep chain warning
        entries.get_mut("1").unwrap().prevent_recursion = true;
        let clean = check_recursion_health("main", &entries);
        assert!(clean.is_empty());
    }

    #[test]
    fn detects_st119_secondary_and_selective_logic_traps() {
        let mut entries = BTreeMap::new();
        let mut e = mk_entry(0, "bad_sec", vec!["主键"], "内容", false, false, None);
        e.selective = false;
        e.keysecondary = vec!["二级键".into()];
        e.selective_logic = Some(9);
        entries.insert("0".into(), e);

        let issues = check_recursion_health("main", &entries);
        let gates: BTreeSet<&str> = issues.iter().map(|i| i.gate.as_str()).collect();
        assert!(gates.contains("secondary_keys_ignored"));
        assert!(gates.contains("invalid_selective_logic"));
    }
}
