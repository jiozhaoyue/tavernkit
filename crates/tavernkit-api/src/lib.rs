use axum::{
    extract::{Path as AxumPath, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post, put},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tavernkit_core::{
    apply_live_book, build_graph, check_project, export_live_book, merge::list_branches, sync_quick_notes,
};
use tavernkit_store::IndexStore;
use tower_http::cors::{Any, CorsLayer};

#[derive(Clone)]
pub struct ApiState {
    pub workspace_root: PathBuf,
    pub db_path: PathBuf,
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
pub struct SearchQuery {
    pub q: String,
    #[serde(default = "default_limit")]
    pub limit: usize,
}

fn default_limit() -> usize {
    20
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

fn resolve_proj(root: &Path, project: &str) -> PathBuf {
    let direct = root.join(project);
    if direct.join("project.yaml").exists() {
        return direct;
    }
    // Search under Lorebooks/
    for entry in walkdir::WalkDir::new(root.join("Lorebooks")).max_depth(4).into_iter().flatten() {
        let p = entry.path();
        if p.is_dir() && p.join("project.yaml").exists() {
            if p.file_name().and_then(|s| s.to_str()).map(|s| s.eq_ignore_ascii_case(project)).unwrap_or(false) {
                return p.to_path_buf();
            }
        }
    }
    direct
}

pub fn build_router(state: Arc<ApiState>) -> Router {
    let cors = CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any);
    Router::new()
        .route("/api/v1/health", get(health))
        .route("/api/v1/openapi.json", get(openapi))
        .route("/api/v1/projects/{project}/branches", get(get_branches))
        .route("/api/v1/projects/{project}/check", get(get_check))
        .route("/api/v1/projects/{project}/graph", get(get_graph))
        .route("/api/v1/projects/{project}/live-book", get(get_live_book))
        .route("/api/v1/projects/{project}/live-book", put(put_live_book))
        .route("/api/v1/projects/{project}/quick-notes/capture", post(post_capture))
        .route("/api/v1/search", get(get_search))
        .layer(cors)
        .with_state(state)
}

async fn health() -> impl IntoResponse {
    Json(json!({ "status": "ok", "service": "tavernkit-api", "version": env!("CARGO_PKG_VERSION") }))
}

async fn openapi() -> impl IntoResponse {
    Json(json!({
        "openapi": "3.1.0",
        "info": { "title": "tavernkit API", "version": env!("CARGO_PKG_VERSION") },
        "paths": {
            "/api/v1/health": { "get": { "summary": "Health check" } },
            "/api/v1/projects/{project}/branches": { "get": { "summary": "List project branches" } },
            "/api/v1/projects/{project}/check": { "get": { "summary": "Run mechanical check gates" } },
            "/api/v1/projects/{project}/graph": { "get": { "summary": "Compute non-hardcoded graph JSON" } },
            "/api/v1/projects/{project}/live-book": {
                "get": { "summary": "Export LIVE_BOOK Markdown" },
                "put": { "summary": "Apply edited LIVE_BOOK back to atomic YAML" }
            },
            "/api/v1/projects/{project}/quick-notes/capture": { "post": { "summary": "Append quick note to QUICK_NOTES.md" } },
            "/api/v1/search": { "get": { "summary": "SQLite FTS5 search across indexed entities" } }
        }
    }))
}

async fn get_branches(State(st): State<Arc<ApiState>>, AxumPath(project): AxumPath<String>) -> impl IntoResponse {
    let pdir = resolve_proj(&st.workspace_root, &project);
    Json(json!({ "project": project, "branches": list_branches(&pdir) }))
}

async fn get_check(State(st): State<Arc<ApiState>>, AxumPath(project): AxumPath<String>) -> impl IntoResponse {
    let pdir = resolve_proj(&st.workspace_root, &project);
    match check_project(&pdir) {
        Ok(rep) => (StatusCode::OK, Json(json!(rep))).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, Json(ErrorBody { error: e.to_string() })).into_response(),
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
        Err(e) => (StatusCode::BAD_REQUEST, Json(ErrorBody { error: e.to_string() })).into_response(),
    }
}

async fn get_live_book(
    State(st): State<Arc<ApiState>>,
    AxumPath(project): AxumPath<String>,
    Query(q): Query<BranchQuery>,
) -> impl IntoResponse {
    let pdir = resolve_proj(&st.workspace_root, &project);
    match export_live_book(&pdir, &q.branch) {
        Ok(md) => (StatusCode::OK, Json(json!({ "branch": q.branch, "content": md }))).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, Json(ErrorBody { error: e.to_string() })).into_response(),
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
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorBody { error: e.to_string() })).into_response();
    }
    let res = apply_live_book(&pdir, &tmp);
    let _ = fs::remove_file(&tmp);
    match res {
        Ok(r) => (StatusCode::OK, Json(json!(r))).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, Json(ErrorBody { error: e.to_string() })).into_response(),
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
        "## 随手丢（待自动分拣）
",
        &format!("## 随手丢（待自动分拣）
- {}
", body.text.trim()),
        1,
    );
    match fs::write(&qn, updated) {
        Ok(_) => (StatusCode::OK, Json(json!({ "status": "captured" }))).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorBody { error: e.to_string() })).into_response(),
    }
}

async fn get_search(State(st): State<Arc<ApiState>>, Query(q): Query<SearchQuery>) -> impl IntoResponse {
    match IndexStore::open(&st.db_path).and_then(|s| s.search(&q.q, q.limit)) {
        Ok(hits) => (StatusCode::OK, Json(json!({ "hits": hits }))).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, Json(ErrorBody { error: e.to_string() })).into_response(),
    }
}
