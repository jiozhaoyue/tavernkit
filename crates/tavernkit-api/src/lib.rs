use axum::{
    extract::{Path as AxumPath, Query, Request, State},
    http::{HeaderMap, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{delete, get, post, put},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tavernkit_core::{
    apply_live_book, build_branch, build_graph, check_project, export_live_book,
    export_system_prompt, merge::list_branches, resolve_branch_entities, sync_quick_notes,
    LayerFilter, PromptExportOptions,
};
use tavernkit_store::{
    archive_one_way, git_workspace_status, list_tree, list_workspace_manifest, mkdir_in_workspace,
    read_file, run_skills, soft_delete_file, write_file, IndexStore, SkillsActionKind, StoreError,
};
use tower_http::cors::{Any, CorsLayer};

#[derive(Clone)]
pub struct ApiState {
    pub workspace_root: PathBuf,
    pub db_path: PathBuf,
    pub api_token: Option<String>,
}

#[derive(Deserialize)]
pub struct BranchQuery {
    #[serde(default = "default_main")]
    pub branch: String,
}

fn default_main() -> String {
    "main".into()
}

#[derive(Deserialize)]
pub struct LiveBookBody {
    pub content: String,
}

#[derive(Deserialize)]
pub struct CaptureBody {
    pub text: String,
}

#[derive(Deserialize)]
pub struct BuildBody {
    #[serde(default = "default_main")]
    pub branch: String,
    #[serde(default = "default_dist")]
    pub out: String,
}

#[derive(Deserialize)]
pub struct ExportPromptBody {
    #[serde(default = "default_main")]
    pub branch: String,
    #[serde(default)]
    pub only_layers: Vec<String>,
    #[serde(default)]
    pub exclude_layers: Vec<String>,
    #[serde(default)]
    pub out_dir: Option<String>,
    #[serde(default)]
    pub filename: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
}

fn default_dist() -> String {
    "dist".into()
}

#[derive(Deserialize)]
pub struct SearchQuery {
    pub q: String,
    #[serde(default = "default_limit")]
    pub limit: usize,
}

fn default_limit() -> usize {
    20
}

#[derive(Deserialize)]
pub struct IndexRebuildBody {
    pub project: String,
    #[serde(default = "default_main")]
    pub branch: String,
}

#[derive(Deserialize)]
pub struct TreeQuery {
    #[serde(default)]
    pub path: String,
    #[serde(default = "default_depth")]
    pub depth: usize,
}

fn default_depth() -> usize {
    4
}

#[derive(Deserialize)]
pub struct FilePathQuery {
    pub path: String,
}

#[derive(Deserialize)]
pub struct FileWriteBody {
    pub path: String,
    pub content: String,
    #[serde(default)]
    pub expected_sha256: Option<String>,
}

#[derive(Deserialize)]
pub struct MkdirBody {
    pub path: String,
}

#[derive(Deserialize, Default)]
pub struct SkillsFilterQuery {
    #[serde(default)]
    pub id: Option<String>,
}

#[derive(Deserialize, Default)]
pub struct SkillsActionBody {
    #[serde(default)]
    pub id: Option<String>,
}

#[derive(Deserialize)]
pub struct ArchiveBody {
    /// Either a shorthand key from workspace.yaml archive_remotes (e.g. "gd", "od")
    /// or a full rclone remote path (e.g. "gd:workspace-repo").
    pub remote: String,
    #[serde(default)]
    pub dry_run: bool,
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

fn store_err_response(e: StoreError) -> Response {
    let status = match e {
        StoreError::Forbidden(_) => StatusCode::FORBIDDEN,
        StoreError::NotFound(_) => StatusCode::NOT_FOUND,
        StoreError::Conflict(_) => StatusCode::CONFLICT,
        _ => StatusCode::BAD_REQUEST,
    };
    (status, Json(ErrorBody { error: e.to_string() })).into_response()
}

fn resolve_proj(root: &Path, project: &str) -> PathBuf {
    let direct = root.join(project);
    if direct.join("project.yaml").exists() {
        return direct;
    }
    if let Ok(manifest) = list_workspace_manifest(root) {
        for node in manifest.nodes {
            if node.id.eq_ignore_ascii_case(project) || node.path.eq_ignore_ascii_case(project) {
                let mut p = root.join(&node.path);
                if let Some(sub) = node.project_subpath {
                    p = p.join(sub);
                }
                if p.join("project.yaml").exists() {
                    return p;
                }
            }
        }
    }
    for entry in walkdir::WalkDir::new(root.join("Lorebooks"))
        .max_depth(4)
        .into_iter()
        .flatten()
    {
        let p = entry.path();
        if p.is_dir() && p.join("project.yaml").exists() {
            if p.file_name()
                .and_then(|s| s.to_str())
                .map(|s| s.eq_ignore_ascii_case(project))
                .unwrap_or(false)
            {
                return p.to_path_buf();
            }
        }
    }
    direct
}

async fn auth_middleware(
    State(st): State<Arc<ApiState>>,
    headers: HeaderMap,
    req: Request,
    next: Next,
) -> Response {
    if req.uri().path() == "/api/v1/health" || req.method() == axum::http::Method::OPTIONS {
        return next.run(req).await;
    }
    if let Some(ref expected) = st.api_token {
        if !expected.is_empty() {
            let bearer = headers
                .get(axum::http::header::AUTHORIZATION)
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.strip_prefix("Bearer "))
                .map(str::trim);
            let custom = headers
                .get("x-tavernkit-token")
                .and_then(|v| v.to_str().ok())
                .map(str::trim);
            if bearer != Some(expected.as_str()) && custom != Some(expected.as_str()) {
                return (
                    StatusCode::UNAUTHORIZED,
                    Json(ErrorBody {
                        error: "missing or invalid API token".into(),
                    }),
                )
                    .into_response();
            }
        }
    }
    next.run(req).await
}

pub fn build_router(state: Arc<ApiState>) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);
    Router::new()
        .route("/api/v1/health", get(health))
        .route("/api/v1/openapi.json", get(openapi))
        .route("/api/v1/workspace", get(get_workspace))
        .route("/api/v1/projects", get(get_projects))
        .route("/api/v1/projects/{project}/branches", get(get_branches))
        .route("/api/v1/projects/{project}/entities", get(get_entities))
        .route("/api/v1/projects/{project}/check", get(get_check))
        .route("/api/v1/projects/{project}/build", post(post_build))
        .route("/api/v1/projects/{project}/export-prompt", post(post_export_prompt))
        .route("/api/v1/projects/{project}/graph", get(get_graph))
        .route("/api/v1/projects/{project}/live-book", get(get_live_book))
        .route("/api/v1/projects/{project}/live-book", put(put_live_book))
        .route(
            "/api/v1/projects/{project}/quick-notes",
            get(get_quick_notes),
        )
        .route(
            "/api/v1/projects/{project}/quick-notes/refresh",
            post(post_quick_notes_refresh),
        )
        .route(
            "/api/v1/projects/{project}/quick-notes/capture",
            post(post_capture),
        )
        .route("/api/v1/files/tree", get(get_files_tree))
        .route("/api/v1/files/content", get(get_file_content))
        .route("/api/v1/files/content", put(put_file_content))
        .route("/api/v1/files/content", delete(delete_file_content))
        .route("/api/v1/files/mkdir", post(post_mkdir))
        .route("/api/v1/search", get(get_search))
        .route("/api/v1/index/rebuild", post(post_index_rebuild))
        .route("/api/v1/skills", get(get_skills))
        .route("/api/v1/skills/sync", post(post_skills_sync))
        .route("/api/v1/skills/verify", post(post_skills_verify))
        .route("/api/v1/skills/update", post(post_skills_update))
        .route("/api/v1/git/status", get(get_git_status))
        .route("/api/v1/archive", post(post_archive))
        .layer(middleware::from_fn_with_state(state.clone(), auth_middleware))
        .layer(cors)
        .with_state(state)
}

async fn health(State(st): State<Arc<ApiState>>) -> impl IntoResponse {
    Json(json!({
        "status": "ok",
        "service": "tavernkit-api",
        "version": env!("CARGO_PKG_VERSION"),
        "auth_enabled": st.api_token.as_deref().map(|s| !s.is_empty()).unwrap_or(false)
    }))
}

async fn openapi() -> impl IntoResponse {
    Json(json!({
        "openapi": "3.1.0",
        "info": { "title": "tavernkit API", "version": env!("CARGO_PKG_VERSION") },
        "paths": {
            "/api/v1/health": { "get": { "summary": "Health check" } },
            "/api/v1/workspace": { "get": { "summary": "Read workspace.yaml manifest, nodes, skills_sources, archive_remotes" } },
            "/api/v1/projects": { "get": { "summary": "List all projects and available branches" } },
            "/api/v1/projects/{project}/branches": { "get": { "summary": "List project branches" } },
            "/api/v1/projects/{project}/entities": { "get": { "summary": "List resolved entities for a branch" } },
            "/api/v1/projects/{project}/check": { "get": { "summary": "Run mechanical check gates" } },
            "/api/v1/projects/{project}/build": { "post": { "summary": "Compile branch worldbook artifacts into dist/" } },
            "/api/v1/projects/{project}/export-prompt": { "post": { "summary": "Export layer-filtered System Instruction Markdown + manifest.json" } },
            "/api/v1/projects/{project}/graph": { "get": { "summary": "Compute non-hardcoded graph JSON" } },
            "/api/v1/projects/{project}/live-book": {
                "get": { "summary": "Export LIVE_BOOK Markdown" },
                "put": { "summary": "Apply edited LIVE_BOOK back to atomic YAML" }
            },
            "/api/v1/projects/{project}/quick-notes": { "get": { "summary": "Read QUICK_NOTES.md" } },
            "/api/v1/projects/{project}/quick-notes/refresh": { "post": { "summary": "Losslessly refresh QUICK_NOTES.md" } },
            "/api/v1/projects/{project}/quick-notes/capture": { "post": { "summary": "Append quick note to QUICK_NOTES.md" } },
            "/api/v1/files/tree": { "get": { "summary": "Browse full-repo workspace directory tree" } },
            "/api/v1/files/content": {
                "get": { "summary": "Read any UTF-8 file in workspace with sha256" },
                "put": { "summary": "Atomically write/create any writable file in workspace (protects originals/)" },
                "delete": { "summary": "Non-destructively soft-delete file into .runtime/trash/" }
            },
            "/api/v1/files/mkdir": { "post": { "summary": "Create directory inside workspace" } },
            "/api/v1/search": { "get": { "summary": "SQLite FTS5 search across indexed entities" } },
            "/api/v1/index/rebuild": { "post": { "summary": "Rebuild SQLite FTS5 index for a project branch" } },
            "/api/v1/skills": { "get": { "summary": "List & verify all declared skills_sources (e.g. SkillPack)" } },
            "/api/v1/skills/sync": { "post": { "summary": "Sync skills_sources to all configured harness targets" } },
            "/api/v1/skills/verify": { "post": { "summary": "Verify all skills targets against upstream" } },
            "/api/v1/skills/update": { "post": { "summary": "Git pull --ff-only upstream skill repos, sync and verify" } },
            "/api/v1/git/status": { "get": { "summary": "Inspect root repo and all git submodules status" } },
            "/api/v1/archive": { "post": { "summary": "Manually trigger one-way non-destructive rclone archive to GD/OD" } }
        }
    }))
}

async fn get_workspace(State(st): State<Arc<ApiState>>) -> impl IntoResponse {
    match list_workspace_manifest(&st.workspace_root) {
        Ok(m) => (StatusCode::OK, Json(json!(m))).into_response(),
        Err(e) => store_err_response(e),
    }
}

async fn get_projects(State(st): State<Arc<ApiState>>) -> impl IntoResponse {
    let manifest = list_workspace_manifest(&st.workspace_root).ok();
    let mut projects = Vec::new();
    if let Some(m) = manifest {
        for n in m.nodes {
            let mut p = st.workspace_root.join(&n.path);
            if let Some(ref sub) = n.project_subpath {
                p = p.join(sub);
            }
            let has_project_yaml = p.join("project.yaml").is_file();
            let branches = if has_project_yaml {
                list_branches(&p)
            } else {
                vec![]
            };
            projects.push(json!({
                "id": n.id,
                "path": n.path,
                "project_subpath": n.project_subpath,
                "kind": n.kind,
                "rating": n.rating,
                "git": n.git,
                "has_project_yaml": has_project_yaml,
                "branches": branches,
            }));
        }
    }
    Json(json!({ "projects": projects }))
}

async fn get_branches(
    State(st): State<Arc<ApiState>>,
    AxumPath(project): AxumPath<String>,
) -> impl IntoResponse {
    let pdir = resolve_proj(&st.workspace_root, &project);
    Json(json!({ "project": project, "branches": list_branches(&pdir) }))
}

async fn get_entities(
    State(st): State<Arc<ApiState>>,
    AxumPath(project): AxumPath<String>,
    Query(q): Query<BranchQuery>,
) -> impl IntoResponse {
    let pdir = resolve_proj(&st.workspace_root, &project);
    match resolve_branch_entities(&pdir, &q.branch) {
        Ok((_proj, _br, ents)) => {
            let list: Vec<_> = ents
                .into_iter()
                .map(|e| {
                    let sources: Vec<String> = e
                        .sources
                        .iter()
                        .map(|s| s.strip_prefix(&st.workspace_root).unwrap_or(s).to_string_lossy().to_string())
                        .collect();
                    json!({
                        "id": e.id,
                        "domain": e.domain,
                        "display_name": e.display_name,
                        "sources": sources,
                    })
                })
                .collect();
            (StatusCode::OK, Json(json!({ "project": project, "branch": q.branch, "count": list.len(), "entities": list }))).into_response()
        }
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ErrorBody {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

async fn get_check(
    State(st): State<Arc<ApiState>>,
    AxumPath(project): AxumPath<String>,
) -> impl IntoResponse {
    let pdir = resolve_proj(&st.workspace_root, &project);
    match check_project(&pdir) {
        Ok(rep) => (StatusCode::OK, Json(json!(rep))).into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ErrorBody {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

async fn post_build(
    State(st): State<Arc<ApiState>>,
    AxumPath(project): AxumPath<String>,
    Json(body): Json<BuildBody>,
) -> impl IntoResponse {
    let pdir = resolve_proj(&st.workspace_root, &project);
    let out_dir = st.workspace_root.join(&body.out);
    match build_branch(&pdir, &body.branch, &out_dir) {
        Ok(res) => (
            StatusCode::OK,
            Json(json!({
                "manifest": res.manifest,
                "out_dir": res.out_dir.strip_prefix(&st.workspace_root).unwrap_or(&res.out_dir).to_string_lossy(),
            })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ErrorBody {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

async fn get_graph(
    State(st): State<Arc<ApiState>>,
    AxumPath(project): AxumPath<String>,
    Query(q): Query<BranchQuery>,
) -> impl IntoResponse {
    let pdir = resolve_proj(&st.workspace_root, &project);
    match build_graph(&pdir, &q.branch) {
        Ok(g) => (StatusCode::OK, Json(json!(g))).into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ErrorBody {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

async fn get_live_book(
    State(st): State<Arc<ApiState>>,
    AxumPath(project): AxumPath<String>,
    Query(q): Query<BranchQuery>,
) -> impl IntoResponse {
    let pdir = resolve_proj(&st.workspace_root, &project);
    match export_live_book(&pdir, &q.branch) {
        Ok(md) => (
            StatusCode::OK,
            Json(json!({ "branch": q.branch, "content": md })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ErrorBody {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

async fn put_live_book(
    State(st): State<Arc<ApiState>>,
    AxumPath(project): AxumPath<String>,
    Json(body): Json<LiveBookBody>,
) -> impl IntoResponse {
    let pdir = resolve_proj(&st.workspace_root, &project);
    let tmp = pdir.join(".live_book_incoming.md");
    if let Err(e) = fs::write(&tmp, &body.content) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorBody {
                error: e.to_string(),
            }),
        )
            .into_response();
    }
    let res = apply_live_book(&pdir, &tmp);
    let _ = fs::remove_file(&tmp);
    match res {
        Ok(r) => (StatusCode::OK, Json(json!(r))).into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ErrorBody {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

async fn get_quick_notes(
    State(st): State<Arc<ApiState>>,
    AxumPath(project): AxumPath<String>,
) -> impl IntoResponse {
    let pdir = resolve_proj(&st.workspace_root, &project);
    let qn = pdir.join("QUICK_NOTES.md");
    if !qn.exists() {
        let _ = sync_quick_notes(&pdir, &qn);
    }
    match fs::read_to_string(&qn) {
        Ok(content) => (StatusCode::OK, Json(json!({ "content": content }))).into_response(),
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(ErrorBody {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

async fn post_quick_notes_refresh(
    State(st): State<Arc<ApiState>>,
    AxumPath(project): AxumPath<String>,
) -> impl IntoResponse {
    let pdir = resolve_proj(&st.workspace_root, &project);
    let qn = pdir.join("QUICK_NOTES.md");
    match sync_quick_notes(&pdir, &qn) {
        Ok(res) => (StatusCode::OK, Json(json!(res))).into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ErrorBody {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

async fn post_capture(
    State(st): State<Arc<ApiState>>,
    AxumPath(project): AxumPath<String>,
    Json(body): Json<CaptureBody>,
) -> impl IntoResponse {
    let pdir = resolve_proj(&st.workspace_root, &project);
    let qn = pdir.join("QUICK_NOTES.md");
    if !qn.exists() {
        let _ = sync_quick_notes(&pdir, &qn);
    }
    let cur = fs::read_to_string(&qn).unwrap_or_default();
    let updated = cur.replacen(
        "## 随手丢（待自动分拣）\n",
        &format!("## 随手丢（待自动分拣）\n- {}\n", body.text.trim()),
        1,
    );
    match fs::write(&qn, updated) {
        Ok(_) => (StatusCode::OK, Json(json!({ "status": "captured" }))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorBody {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

async fn get_files_tree(
    State(st): State<Arc<ApiState>>,
    Query(q): Query<TreeQuery>,
) -> impl IntoResponse {
    match list_tree(&st.workspace_root, &q.path, q.depth) {
        Ok(nodes) => (StatusCode::OK, Json(json!({ "path": q.path, "nodes": nodes }))).into_response(),
        Err(e) => store_err_response(e),
    }
}

async fn get_file_content(
    State(st): State<Arc<ApiState>>,
    Query(q): Query<FilePathQuery>,
) -> impl IntoResponse {
    match read_file(&st.workspace_root, &q.path) {
        Ok(fc) => (StatusCode::OK, Json(json!(fc))).into_response(),
        Err(e) => store_err_response(e),
    }
}

async fn put_file_content(
    State(st): State<Arc<ApiState>>,
    Json(body): Json<FileWriteBody>,
) -> impl IntoResponse {
    match write_file(
        &st.workspace_root,
        &body.path,
        &body.content,
        body.expected_sha256.as_deref(),
    ) {
        Ok(res) => (StatusCode::OK, Json(json!(res))).into_response(),
        Err(e) => store_err_response(e),
    }
}

async fn delete_file_content(
    State(st): State<Arc<ApiState>>,
    Query(q): Query<FilePathQuery>,
) -> impl IntoResponse {
    match soft_delete_file(&st.workspace_root, &q.path) {
        Ok(res) => (StatusCode::OK, Json(json!(res))).into_response(),
        Err(e) => store_err_response(e),
    }
}

async fn post_mkdir(
    State(st): State<Arc<ApiState>>,
    Json(body): Json<MkdirBody>,
) -> impl IntoResponse {
    match mkdir_in_workspace(&st.workspace_root, &body.path) {
        Ok(path) => (StatusCode::OK, Json(json!({ "path": path, "created": true }))).into_response(),
        Err(e) => store_err_response(e),
    }
}

async fn get_search(
    State(st): State<Arc<ApiState>>,
    Query(q): Query<SearchQuery>,
) -> impl IntoResponse {
    match IndexStore::open(&st.db_path).and_then(|s| s.search(&q.q, q.limit)) {
        Ok(hits) => (StatusCode::OK, Json(json!({ "hits": hits }))).into_response(),
        Err(e) => store_err_response(e),
    }
}

async fn post_index_rebuild(
    State(st): State<Arc<ApiState>>,
    Json(body): Json<IndexRebuildBody>,
) -> impl IntoResponse {
    let pdir = resolve_proj(&st.workspace_root, &body.project);
    match IndexStore::open(&st.db_path).and_then(|mut s| s.rebuild_branch(&pdir, &body.branch)) {
        Ok(n) => (
            StatusCode::OK,
            Json(json!({ "project": body.project, "branch": body.branch, "indexed": n })),
        )
            .into_response(),
        Err(e) => store_err_response(e),
    }
}

async fn get_skills(
    State(st): State<Arc<ApiState>>,
    Query(q): Query<SkillsFilterQuery>,
) -> impl IntoResponse {
    match run_skills(&st.workspace_root, SkillsActionKind::Status, q.id.as_deref()) {
        Ok(rep) => (StatusCode::OK, Json(json!(rep))).into_response(),
        Err(e) => store_err_response(e),
    }
}

async fn post_skills_sync(
    State(st): State<Arc<ApiState>>,
    body: Option<Json<SkillsActionBody>>,
) -> impl IntoResponse {
    let filter_id = body.and_then(|b| b.0.id);
    match run_skills(
        &st.workspace_root,
        SkillsActionKind::Sync,
        filter_id.as_deref(),
    ) {
        Ok(rep) => {
            let code = if rep.ok {
                StatusCode::OK
            } else {
                StatusCode::INTERNAL_SERVER_ERROR
            };
            (code, Json(json!(rep))).into_response()
        }
        Err(e) => store_err_response(e),
    }
}

async fn post_skills_verify(
    State(st): State<Arc<ApiState>>,
    body: Option<Json<SkillsActionBody>>,
) -> impl IntoResponse {
    let filter_id = body.and_then(|b| b.0.id);
    match run_skills(
        &st.workspace_root,
        SkillsActionKind::Verify,
        filter_id.as_deref(),
    ) {
        Ok(rep) => (StatusCode::OK, Json(json!(rep))).into_response(),
        Err(e) => store_err_response(e),
    }
}

async fn post_skills_update(
    State(st): State<Arc<ApiState>>,
    body: Option<Json<SkillsActionBody>>,
) -> impl IntoResponse {
    let filter_id = body.and_then(|b| b.0.id);
    match run_skills(
        &st.workspace_root,
        SkillsActionKind::Update,
        filter_id.as_deref(),
    ) {
        Ok(rep) => {
            let code = if rep.ok {
                StatusCode::OK
            } else {
                StatusCode::INTERNAL_SERVER_ERROR
            };
            (code, Json(json!(rep))).into_response()
        }
        Err(e) => store_err_response(e),
    }
}

async fn get_git_status(State(st): State<Arc<ApiState>>) -> impl IntoResponse {
    match git_workspace_status(&st.workspace_root) {
        Ok(rep) => (StatusCode::OK, Json(json!(rep))).into_response(),
        Err(e) => store_err_response(e),
    }
}

async fn post_archive(
    State(st): State<Arc<ApiState>>,
    Json(body): Json<ArchiveBody>,
) -> impl IntoResponse {
    let resolved_remote = if body.remote.contains(':') {
        body.remote.clone()
    } else if let Ok(m) = list_workspace_manifest(&st.workspace_root) {
        m.archive_remotes
            .get(&body.remote)
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .unwrap_or(body.remote.clone())
    } else {
        body.remote.clone()
    };
    match archive_one_way(&st.workspace_root, &resolved_remote, body.dry_run) {
        Ok(res) => (StatusCode::OK, Json(json!(res))).into_response(),
        Err(e) => store_err_response(e),
    }
}

async fn post_export_prompt(
    State(st): State<Arc<ApiState>>,
    AxumPath(project): AxumPath<String>,
    Json(body): Json<ExportPromptBody>,
) -> impl IntoResponse {
    let pdir = resolve_proj(&st.workspace_root, &project);
    let out_dir = match body.out_dir {
        Some(ref d) => {
            let p = PathBuf::from(d);
            if p.is_absolute() { p } else { st.workspace_root.join(p) }
        }
        None => st.workspace_root.join(".runtime/prompt-exports").join(&project),
    };
    let opts = PromptExportOptions {
        branch: body.branch,
        filter: LayerFilter {
            only_layers: body.only_layers,
            exclude_layers: body.exclude_layers,
        },
        prepend: None,
        title: body.title,
    };
    match export_system_prompt(&pdir, &opts, &out_dir, body.filename.as_deref()) {
        Ok(res) => (
            StatusCode::OK,
            Json(json!({
                "out_file": res.out_file.display().to_string(),
                "manifest_file": res.manifest_file.display().to_string(),
                "manifest": res.manifest,
            })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ErrorBody {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}
