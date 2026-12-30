use clap::{Parser, Subcommand};
use std::fs;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;
use tavernkit_api::{build_router, ApiState};
use tavernkit_core::{
    apply_live_book, build_branch, build_graph, check_project, export_live_book,
    export_system_prompt, sync_quick_notes, LayerFilter, PromptExportOptions,
};
use tavernkit_store::{archive_one_way, run_skills, IndexStore, SkillsActionKind};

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
        /// Output directory (e.g. <derived-root>/prompt-exports/...)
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
    /// Manage declarative skills_sources (e.g. SkillPack) across multi-harness targets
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
        /// Optional Bearer API token for remote/LAN write protection (or env TAVERNKIT_API_TOKEN)
        #[arg(long)]
        token: Option<String>,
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

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Check { project, json } => {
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
                let md = export_live_book(&project, &branch)?;
                let target = out.unwrap_or_else(|| project.join("LIVE_BOOK.md"));
                fs::write(&target, md)?;
                println!("[tavernkit live-book export] wrote {}", target.display());
            }
            LiveBookAction::Apply { project, file } => {
                let res = apply_live_book(&project, &file)?;
                println!(
                    "[tavernkit live-book apply] checked={} updated={:?}",
                    res.files_checked, res.files_updated
                );
            }
        },
        Cmd::QuickNotes { project, file } => {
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
        } => {
            let addr: SocketAddr = match bind {
                Some(b) => b,
                None => format!("{host}:{port}").parse()?,
            };
            let db_path = db.unwrap_or_else(|| workspace.join(".runtime/tavernkit.sqlite"));
            let state = Arc::new(ApiState {
                workspace_root: workspace,
                db_path,
                api_token: token.or_else(|| std::env::var("TAVERNKIT_API_TOKEN").ok()),
            });
            let app = build_router(state);
            let listener = tokio::net::TcpListener::bind(addr).await?;
            println!("[tavernkit serve] listening on http://{addr}");
            axum::serve(listener, app).await?;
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
    }
    Ok(())
}
