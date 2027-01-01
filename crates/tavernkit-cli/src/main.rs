use clap::{Parser, Subcommand};
use std::collections::BTreeMap;
use std::fs;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use tavernkit_api::{build_router, ApiState};
use tavernkit_core::{
    apply_live_book, build_branch, build_graph, check_project, consume_unlock_requests,
    emit_editor_workspace, export_live_book, export_system_prompt, lock_target,
    merge::yaml_to_clean_string, resolve_branch_entities, sync_quick_notes, triage_notes,
    unlock_target, verify_locks, LayerFilter, LockKind, PromptExportOptions,
};
use tavernkit_store::{
    archive_one_way, git_workspace_status, list_workspace_manifest, run_skills, IndexStore,
    SkillsActionKind,
};

#[derive(Parser)]
#[command(
    name = "tavernkit",
    version,
    about = "Git-native layered worldbook compiler and RP asset governance toolkit"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Run mechanical check gates (YAML syntax, pure-canon zero-{{user}}, forbidden terms, SFW isolation)
    Check {
        project: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Compile standardized dist/<project>/<branch>/ artifact matrix
    Build {
        project: PathBuf,
        #[arg(long, default_value = "main")]
        branch: String,
        #[arg(long, default_value = "dist")]
        out: PathBuf,
    },
    /// Export layer-filtered System Instruction Markdown (e.g. for Google AI Studio) + manifest.json
    ExportPrompt {
        project: PathBuf,
        #[arg(long, default_value = "main")]
        branch: String,
        /// Comma-separated allowlist of stack layers to include
        #[arg(long, value_delimiter = ',')]
        only_layers: Vec<String>,
        /// Comma-separated denylist of stack layers to exclude (e.g. base,layers/tv_s1,layers/movie_recap)
        #[arg(long, value_delimiter = ',')]
        exclude_layers: Vec<String>,
        /// Optional Markdown/text file to prepend before the exported setting
        #[arg(long)]
        prepend: Option<PathBuf>,
        /// Optional custom H1 heading
        #[arg(long)]
        title: Option<String>,
        /// Output directory (e.g. <derived-root>/prompt-exports/<project>)
        #[arg(long)]
        out: PathBuf,
        /// Output filename inside --out
        #[arg(long)]
        filename: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Export or apply continuous readable/editable LIVE_BOOK.md
    LiveBook {
        #[command(subcommand)]
        action: LiveBookAction,
    },
    /// Generate or refresh flat fine-grained QUICK_NOTES.md (100% lossless)
    QuickNotes {
        project: PathBuf,
        #[arg(long)]
        file: Option<PathBuf>,
    },
    /// Compute non-hardcoded graph.json (branches, media stacks, entity references)
    Graph {
        project: PathBuf,
        #[arg(long, default_value = "main")]
        branch: String,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Manage rebuildable SQLite FTS5 index
    Index {
        #[command(subcommand)]
        action: IndexAction,
    },
    /// Manage declarative skills_sources across multi-harness targets
    Skills {
        #[command(subcommand)]
        action: SkillsAction,
    },
    /// Start isomorphic axum REST backend (shared by standalone/Docker/ST server plugin)
    Serve {
        /// Explicit bind address (overrides --host / --port, e.g. 0.0.0.0:7788)
        #[arg(long)]
        bind: Option<SocketAddr>,
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(long, default_value_t = 7788)]
        port: u16,
        #[arg(long, default_value = ".")]
        workspace: PathBuf,
        #[arg(long)]
        db: Option<PathBuf>,
        /// API token required for non-loopback binds (or env TAVERNKIT_API_TOKEN)
        #[arg(long)]
        token: Option<String>,
        /// Explicit allowed CORS origins (repeat flag or comma-separated env TAVERNKIT_CORS_ORIGINS)
        #[arg(long)]
        cors_origin: Vec<String>,
        /// Optional read-only directory containing JSON datasets for /api/v1/datasets
        #[arg(long)]
        datasets_dir: Option<PathBuf>,
        /// Optional static UI bundle directory (e.g. ui/dist) served at /
        #[arg(long)]
        ui_dist: Option<PathBuf>,
        /// Run API in read-only mode (reject mutating POST/PUT/DELETE requests)
        #[arg(long)]
        read_only: bool,
    },
    /// Manual non-destructive one-way cloud archive mirror (GD/OD via rclone copy --backup-dir)
    Archive {
        #[arg(long)]
        src: PathBuf,
        #[arg(long)]
        remote: String,
        #[arg(long)]
        dry_run: bool,
    },
    /// Optional managed upstream toolchains (e.g. StageDog for TS/Vue scripts)
    Toolchain {
        #[command(subcommand)]
        action: ToolchainAction,
    },
    /// Lock a YAML key path, Markdown @lock block, or line range in .tavernkit/locks.yaml
    Lock {
        project: PathBuf,
        #[arg(long)]
        id: String,
        #[arg(long)]
        file: String,
        /// yaml-key | md-block | line-range
        #[arg(long, default_value = "yaml-key")]
        kind: String,
        #[arg(long)]
        selector: String,
        #[arg(long, default_value = "")]
        reason: String,
    },
    /// Unlock a previously locked target by ID (required before editing locked content)
    Unlock {
        project: PathBuf,
        #[arg(long)]
        id: String,
        #[arg(long, default_value = "")]
        reason: String,
    },
    /// Verify active locks (optionally consuming checked items from UNLOCK_REQUESTS.md first)
    LockCheck {
        project: PathBuf,
        #[arg(long)]
        consume_requests: bool,
        #[arg(long)]
        json: bool,
    },
    /// Pre-check QUICK_NOTES.md / notes/*.md tagged with #src: and #origin: for manga/tv layering
    Triage {
        project: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Workspace-level logical unit commands (e.g. emit multi-root .code-workspace files)
    Workspace {
        #[command(subcommand)]
        action: WorkspaceAction,
    },
    /// Compare resolved entities between two branches of a project (or unit_id)
    Diff {
        project: PathBuf,
        #[arg(long, default_value = "canon_manga")]
        from: String,
        #[arg(long, default_value = "main")]
        to: String,
        #[arg(long)]
        json: bool,
    },
    /// Inspect Git root/submodule cleanliness and verify (or sync) declared skills_sources
    Sync {
        #[arg(long, default_value = ".")]
        workspace: PathBuf,
        /// Sync skills_sources targets instead of read-only verify
        #[arg(long)]
        apply_skills: bool,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
enum WorkspaceAction {
    /// Emit multi-root .code-workspace files for logical units (main + facets + dependencies)
    EmitEditor {
        #[arg(long, default_value = ".")]
        workspace: PathBuf,
        #[arg(long)]
        unit: Option<String>,
        #[arg(long)]
        all: bool,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
enum LiveBookAction {
    Export {
        project: PathBuf,
        #[arg(long, default_value = "main")]
        branch: String,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    Apply {
        project: PathBuf,
        #[arg(long, alias = "input")]
        file: PathBuf,
    },
}

#[derive(Subcommand)]
enum IndexAction {
    Rebuild {
        project: PathBuf,
        #[arg(long, default_value = "main")]
        branch: String,
        #[arg(long, default_value = ".runtime/tavernkit.sqlite")]
        db: PathBuf,
    },
    Search {
        query: String,
        #[arg(long, default_value = ".runtime/tavernkit.sqlite")]
        db: PathBuf,
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
}

#[derive(Subcommand)]
enum SkillsAction {
    /// Inspect configured skills_sources and verify every target (read-only)
    Status {
        #[arg(long, default_value = ".")]
        workspace: PathBuf,
        #[arg(long)]
        id: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Sync skills_sources into all configured targets and verify
    Sync {
        #[arg(long, default_value = ".")]
        workspace: PathBuf,
        #[arg(long)]
        id: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Verify all configured skills targets (exit 1 on drift)
    Verify {
        #[arg(long, default_value = ".")]
        workspace: PathBuf,
        #[arg(long)]
        id: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Git pull --ff-only upstream skill repos, then sync and verify
    Update {
        #[arg(long, default_value = ".")]
        workspace: PathBuf,
        #[arg(long)]
        id: Option<String>,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
enum ToolchainAction {
    Status,
    Update { name: String },
}

fn toolchain_cache_dir(name: &str) -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home)
        .join(".cache/tavernkit/toolchains")
        .join(name)
}

fn print_skills_report(rep: &tavernkit_store::SkillsRunReport, as_json: bool) -> Result<(), Box<dyn std::error::Error>> {
    if as_json {
        println!("{}", serde_json::to_string_pretty(rep)?);
    } else {
        for src in &rep.sources {
            println!(
                "[SOURCE] {} @ {} ({} skills, lang={})",
                src.id,
                src.head,
                src.upstream_skills.len(),
                src.language
            );
            for t in &src.targets {
                let tag = if t.ok { "PASS" } else { "FAIL" };
                println!("  [{tag}] {} -> {} ({})", t.kind, t.path, t.detail);
            }
        }
    }
    Ok(())
}

fn resolve_project_arg_from(raw: &Path, start_dir: &Path) -> PathBuf {
    if raw.is_dir() {
        return raw.to_path_buf();
    }
    let key = raw.to_string_lossy();
    if key.is_empty() || key.contains('/') || key.contains('\\') {
        return raw.to_path_buf();
    }
    let mut cur = Some(start_dir);
    for _ in 0..3 {
        let Some(dir) = cur else { break };
        if dir.join("workspace.yaml").is_file() {
            if let Ok(manifest) = list_workspace_manifest(dir) {
                if let Some(node) = manifest
                    .nodes
                    .iter()
                    .find(|n| n.id.eq_ignore_ascii_case(key.trim()))
                {
                    let mut target = dir.join(&node.path);
                    if let Some(ref sub) = node.project_subpath {
                        if !sub.trim().is_empty() {
                            target = target.join(sub.trim());
                        }
                    }
                    if target.is_dir() {
                        return target;
                    }
                }
            }
            break;
        }
        cur = dir.parent();
    }
    raw.to_path_buf()
}

fn resolve_project_arg(raw: &Path) -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    resolve_project_arg_from(raw, &cwd)
}

fn compute_branch_diff(
    project: &Path,
    from: &str,
    to: &str,
) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    let (_, _, from_docs) = resolve_branch_entities(project, from)?;
    let (_, _, to_docs) = resolve_branch_entities(project, to)?;

    let from_map: BTreeMap<String, (&tavernkit_core::EntityDoc, String)> = from_docs
        .iter()
        .map(|d| (format!("{}/{}", d.domain, d.id), (d, yaml_to_clean_string(&d.data))))
        .collect();
    let to_map: BTreeMap<String, (&tavernkit_core::EntityDoc, String)> = to_docs
        .iter()
        .map(|d| (format!("{}/{}", d.domain, d.id), (d, yaml_to_clean_string(&d.data))))
        .collect();

    let mut added = Vec::new();
    let mut removed = Vec::new();
    let mut changed = Vec::new();

    for (k, (doc, _)) in &to_map {
        if !from_map.contains_key(k) {
            added.push(serde_json::json!({ "key": k, "display_name": doc.display_name }));
        }
    }
    for (k, (doc, _)) in &from_map {
        if !to_map.contains_key(k) {
            removed.push(serde_json::json!({ "key": k, "display_name": doc.display_name }));
        }
    }
    for (k, (to_doc, to_yaml)) in &to_map {
        if let Some((_, from_yaml)) = from_map.get(k) {
            if from_yaml != to_yaml {
                changed.push(serde_json::json!({
                    "key": k,
                    "display_name": to_doc.display_name,
                    "sources": to_doc.sources.iter().map(|p| p.display().to_string()).collect::<Vec<_>>(),
                }));
            }
        }
    }

    Ok(serde_json::json!({
        "from": from,
        "to": to,
        "added_count": added.len(),
        "removed_count": removed.len(),
        "changed_count": changed.len(),
        "added": added,
        "removed": removed,
        "changed": changed,
    }))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Check { project, json } => {
            let project = resolve_project_arg(&project);
            let rep = check_project(&project)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&rep)?);
            } else {
                println!(
                    "[tavernkit check] project={} entities={} branches={} errors={} warnings={}",
                    rep.project, rep.entity_count, rep.branch_count, rep.errors, rep.warnings
                );
                for iss in &rep.issues {
                    println!(
                        "  [{:?}] ({}) {} -> {}",
                        iss.severity, iss.gate, iss.path, iss.message
                    );
                }
            }
            if rep.errors > 0 {
                std::process::exit(1);
            }
        }
        Cmd::Build {
            project,
            branch,
            out,
        } => {
            let project = resolve_project_arg(&project);
            let res = build_branch(&project, &branch, &out)?;
            println!(
                "[tavernkit build] project={} branch={} entities={} out={}",
                res.manifest.project,
                res.manifest.branch,
                res.manifest.entity_count,
                res.out_dir.display()
            );
        }
        Cmd::ExportPrompt {
            project,
            branch,
            only_layers,
            exclude_layers,
            prepend,
            title,
            out,
            filename,
            json,
        } => {
            let project = resolve_project_arg(&project);
            let opts = PromptExportOptions {
                branch,
                filter: LayerFilter {
                    only_layers: only_layers.into_iter().filter(|s| !s.trim().is_empty()).collect(),
                    exclude_layers: exclude_layers.into_iter().filter(|s| !s.trim().is_empty()).collect(),
                },
                prepend,
                title,
            };
            let res = export_system_prompt(&project, &opts, &out, filename.as_deref())?;
            if json {
                println!("{}", serde_json::to_string_pretty(&res)?);
            } else {
                println!(
                    "[tavernkit export-prompt] out={} entities={} chars={} est_tokens={} active_layers={:?}",
                    res.out_file.display(),
                    res.manifest.entity_count,
                    res.manifest.char_count,
                    res.manifest.estimated_tokens,
                    res.manifest.active_layers
                );
            }
        }
        Cmd::LiveBook { action } => match action {
            LiveBookAction::Export {
                project,
                branch,
                out,
            } => {
                let project = resolve_project_arg(&project);
                let md = export_live_book(&project, &branch)?;
                let target = out.unwrap_or_else(|| project.join("LIVE_BOOK.md"));
                fs::write(&target, md)?;
                println!("[tavernkit live-book export] wrote {}", target.display());
            }
            LiveBookAction::Apply { project, file } => {
                let project = resolve_project_arg(&project);
                let res = apply_live_book(&project, &file)?;
                println!(
                    "[tavernkit live-book apply] checked={} updated={:?}",
                    res.files_checked, res.files_updated
                );
            }
        },
        Cmd::QuickNotes { project, file } => {
            let project = resolve_project_arg(&project);
            let target = file.unwrap_or_else(|| project.join("QUICK_NOTES.md"));
            let res = sync_quick_notes(&project, &target)?;
            println!(
                "[tavernkit quick-notes] wrote {} (slots={}, preserved={}, orphaned={})",
                target.display(),
                res.total_slots,
                res.preserved_sections,
                res.orphaned_sections
            );
        }
        Cmd::Graph {
            project,
            branch,
            out,
        } => {
            let project = resolve_project_arg(&project);
            let g = build_graph(&project, &branch)?;
            let txt = serde_json::to_string_pretty(&g)?;
            if let Some(p) = out {
                fs::write(&p, &txt)?;
                println!("[tavernkit graph] wrote {}", p.display());
            } else {
                println!("{txt}");
            }
        }
        Cmd::Index { action } => match action {
            IndexAction::Rebuild {
                project,
                branch,
                db,
            } => {
                let project = resolve_project_arg(&project);
                let mut store = IndexStore::open(&db)?;
                let n = store.rebuild_branch(&project, &branch)?;
                println!(
                    "[tavernkit index rebuild] indexed {n} entities into {}",
                    db.display()
                );
            }
            IndexAction::Search { query, db, limit } => {
                let store = IndexStore::open(&db)?;
                let hits = store.search(&query, limit)?;
                println!("{}", serde_json::to_string_pretty(&hits)?);
            }
        },
        Cmd::Skills { action } => {
            let (kind, ws, id, json) = match action {
                SkillsAction::Status { workspace, id, json } => {
                    (SkillsActionKind::Status, workspace, id, json)
                }
                SkillsAction::Sync { workspace, id, json } => {
                    (SkillsActionKind::Sync, workspace, id, json)
                }
                SkillsAction::Verify { workspace, id, json } => {
                    (SkillsActionKind::Verify, workspace, id, json)
                }
                SkillsAction::Update { workspace, id, json } => {
                    (SkillsActionKind::Update, workspace, id, json)
                }
            };
            let rep = run_skills(&ws, kind, id.as_deref())?;
            print_skills_report(&rep, json)?;
            if !rep.ok {
                std::process::exit(1);
            }
        }
        Cmd::Serve {
            bind,
            host,
            port,
            workspace,
            db,
            token,
            cors_origin,
            datasets_dir,
            ui_dist,
            read_only,
        } => {
            let addr: SocketAddr = match bind {
                Some(b) => b,
                None => format!("{host}:{port}").parse()?,
            };
            let api_token = token
                .or_else(|| std::env::var("TAVERNKIT_API_TOKEN").ok())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            let bind_is_loopback = addr.ip().is_loopback();
            if !bind_is_loopback && api_token.is_none() {
                return Err(format!(
                    "Refusing to bind non-loopback address {addr} without --token or TAVERNKIT_API_TOKEN"
                )
                .into());
            }
            let mut allowed_origins = cors_origin;
            if allowed_origins.is_empty() {
                if let Ok(env_origins) = std::env::var("TAVERNKIT_CORS_ORIGINS") {
                    allowed_origins = env_origins
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                }
            }
            let db_path = db.unwrap_or_else(|| workspace.join(".runtime/tavernkit.sqlite"));
            let state = Arc::new(ApiState {
                workspace_root: workspace,
                db_path,
                api_token,
                bind_is_loopback,
                allowed_origins,
                datasets_dir,
                ui_dist_dir: ui_dist,
                read_only,
                auth_limiter: Arc::new(tavernkit_api::AuthLimiter::default()),
            });
            let app = build_router(state);
            let listener = tokio::net::TcpListener::bind(addr).await?;
            println!("[tavernkit serve] listening on http://{addr}");
            axum::serve(
                listener,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await?;
        }
        Cmd::Archive {
            src,
            remote,
            dry_run,
        } => {
            let res = archive_one_way(&src, &remote, dry_run)?;
            println!(
                "[tavernkit archive] remote={} backup_dir={} dry_run={}",
                res.remote, res.backup_dir, res.dry_run
            );
        }
        Cmd::Toolchain { action } => match action {
            ToolchainAction::Status => {
                let sd = toolchain_cache_dir("stagedog");
                println!(
                    "stagedog: {}",
                    if sd.exists() {
                        sd.display().to_string()
                    } else {
                        "not installed (on-demand)".into()
                    }
                );
            }
            ToolchainAction::Update { name } => {
                if name != "stagedog" {
                    return Err(format!("Unsupported toolchain: {name}").into());
                }
                let dir = toolchain_cache_dir("stagedog");
                if dir.exists() {
                    let st = Command::new("git")
                        .args(["-C", &dir.to_string_lossy(), "pull", "--ff-only"])
                        .status()?;
                    if !st.success() {
                        return Err("git pull failed for stagedog toolchain".into());
                    }
                } else {
                    if let Some(p) = dir.parent() {
                        fs::create_dir_all(p)?;
                    }
                    let st = Command::new("git")
                        .args([
                            "clone",
                            "--depth",
                            "1",
                            "https://github.com/StageDog/tavern_helper_template.git",
                            &dir.to_string_lossy(),
                        ])
                        .status()?;
                    if !st.success() {
                        return Err("git clone failed for stagedog toolchain".into());
                    }
                }
                println!("[tavernkit toolchain] stagedog ready at {}", dir.display());
            }
        },
        Cmd::Lock {
            project,
            id,
            file,
            kind,
            selector,
            reason,
        } => {
            let project = resolve_project_arg(&project);
            let lock_kind = match kind.as_str() {
                "yaml-key" | "yaml_key" => LockKind::YamlKey,
                "md-block" | "md_block" => LockKind::MdBlock,
                "line-range" | "line_range" => LockKind::LineRange,
                other => return Err(format!("Unsupported lock kind: {other}").into()),
            };
            let entry = lock_target(&project, &id, &file, lock_kind, &selector, &reason)?;
            println!(
                "[tavernkit lock] id={} file={} selector={} sha256={}",
                entry.id, entry.file, entry.selector, entry.sha256
            );
        }
        Cmd::Unlock {
            project,
            id,
            reason,
        } => {
            let project = resolve_project_arg(&project);
            let entry = unlock_target(&project, &id, &reason)?;
            println!(
                "[tavernkit unlock] id={} status={:?} reason={}",
                entry.id, entry.status, entry.reason
            );
        }
        Cmd::LockCheck {
            project,
            consume_requests,
            json,
        } => {
            let project = resolve_project_arg(&project);
            let consumed = if consume_requests {
                consume_unlock_requests(&project, None)?
            } else {
                Vec::new()
            };
            let violations = verify_locks(&project)?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "consumed_unlock_requests": consumed,
                        "violations": violations,
                    }))?
                );
            } else {
                if !consumed.is_empty() {
                    println!("[tavernkit lock-check] consumed unlock requests: {consumed:?}");
                }
                println!("[tavernkit lock-check] violations={}", violations.len());
                for v in &violations {
                    println!("  [FAIL] {} ({} [{}]) -> {}", v.id, v.file, v.selector, v.message);
                }
            }
            if !violations.is_empty() {
                std::process::exit(1);
            }
        }
        Cmd::Triage { project, json } => {
            let project = resolve_project_arg(&project);
            let rep = triage_notes(&project)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&rep)?);
            } else {
                println!(
                    "[tavernkit triage] project={} files={} items={}",
                    rep.project,
                    rep.scanned_files.len(),
                    rep.total_items
                );
                for it in &rep.items {
                    println!(
                        "  [{:?}] {}:{} src={:?} origin={:?} -> {}",
                        it.verdict, it.source_file, it.line, it.src_tag, it.origin_tag, it.recommendation
                    );
                }
            }
        }
        Cmd::Workspace { action } => match action {
            WorkspaceAction::EmitEditor {
                workspace,
                unit,
                all,
                json,
            } => {
                let emitted = emit_editor_workspace(&workspace, unit.as_deref(), all)?;
                if json {
                    println!("{}", serde_json::to_string_pretty(&emitted)?);
                } else {
                    for e in &emitted {
                        println!(
                            "[tavernkit workspace emit-editor] unit={} folders={} out={}",
                            e.unit_id,
                            e.folder_count,
                            e.output_file.display()
                        );
                    }
                }
            }
        },
        Cmd::Diff {
            project,
            from,
            to,
            json,
        } => {
            let project = resolve_project_arg(&project);
            let diff = compute_branch_diff(&project, &from, &to)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&diff)?);
            } else {
                println!(
                    "[tavernkit diff] project={} {} -> {} (+{} -{} ~{})",
                    project.display(),
                    from,
                    to,
                    diff["added_count"],
                    diff["removed_count"],
                    diff["changed_count"]
                );
                if let Some(arr) = diff["added"].as_array() {
                    for item in arr {
                        println!("  [+] {} ({})", item["key"].as_str().unwrap_or(""), item["display_name"].as_str().unwrap_or(""));
                    }
                }
                if let Some(arr) = diff["removed"].as_array() {
                    for item in arr {
                        println!("  [-] {} ({})", item["key"].as_str().unwrap_or(""), item["display_name"].as_str().unwrap_or(""));
                    }
                }
                if let Some(arr) = diff["changed"].as_array() {
                    for item in arr {
                        println!("  [~] {} ({})", item["key"].as_str().unwrap_or(""), item["display_name"].as_str().unwrap_or(""));
                    }
                }
            }
        }
        Cmd::Sync {
            workspace,
            apply_skills,
            json,
        } => {
            let git_status = git_workspace_status(&workspace)?;
            let action = if apply_skills {
                SkillsActionKind::Sync
            } else {
                SkillsActionKind::Verify
            };
            let skills_report = run_skills(&workspace, action, None)?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "git": git_status,
                        "skills": skills_report,
                    }))?
                );
            } else {
                println!(
                    "[tavernkit sync] root={} dirty={} submodules={}",
                    git_status.root.branch,
                    git_status.root.dirty_count,
                    git_status.submodules.len()
                );
                for sub in &git_status.submodules {
                    println!(
                        "  [GIT] {} ({}) dirty={}",
                        sub.name, sub.branch, sub.dirty_count
                    );
                }
                print_skills_report(&skills_report, false)?;
            }
            if !skills_report.ok {
                std::process::exit(1);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_unit_id_shorthand() {
        let base = std::env::temp_dir().join(format!("tk-cli-unit-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let proj = base.join("Lorebooks/DemoWork");
        fs::create_dir_all(proj.join("entities/characters/hero")).unwrap();
        fs::write(
            base.join("workspace.yaml"),
            "workspace: test\nnodes:\n  - id: demo_work\n    path: Lorebooks/DemoWork\n    kind: work\n    rating: sfw\n",
        )
        .unwrap();

        let resolved = resolve_project_arg_from(Path::new("demo_work"), &base);
        assert_eq!(resolved, proj);

        let direct = resolve_project_arg_from(&proj, &base);
        assert_eq!(direct, proj);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn test_compute_branch_diff_detects_added_and_changed() {
        let base = std::env::temp_dir().join(format!("tk-cli-diff-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("branches")).unwrap();
        fs::create_dir_all(base.join("entities/characters/hero/layers")).unwrap();
        fs::create_dir_all(base.join("entities/characters/extra/layers")).unwrap();
        fs::write(base.join("project.yaml"), "name: demo\ndomains: [characters]\n").unwrap();
        fs::write(base.join("branches/a.yaml"), "stack: [base]\n").unwrap();
        fs::write(base.join("branches/b.yaml"), "stack: [base, layers/au]\n").unwrap();
        fs::write(base.join("entities/characters/hero/base.yaml"), "姓名: Alice\n").unwrap();
        fs::write(base.join("entities/characters/hero/layers/au.yaml"), "姓名: Alice AU\n").unwrap();
        fs::write(base.join("entities/characters/extra/layers/au.yaml"), "姓名: Bob\n").unwrap();

        let diff = compute_branch_diff(&base, "a", "b").unwrap();
        assert_eq!(diff["added_count"], 1);
        assert_eq!(diff["changed_count"], 1);
        assert_eq!(diff["removed_count"], 0);

        let _ = fs::remove_dir_all(&base);
    }
}
