use axum::{
    extract::{ConnectInfo, Path as AxumPath, Query, Request, State},
    http::{header, HeaderMap, HeaderValue, Method, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{delete, get, post, put},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use subtle::ConstantTimeEq;
use tavernkit_core::{
    apply_live_book, build_graph, check_project, export_live_book,
    export_system_prompt, load_lock_ledger, merge::list_branches, resolve_branch_entities,
    sync_quick_notes, verify_locks, LayerFilter, PromptExportOptions,
};
use tavernkit_store::{
    archive_one_way, git_workspace_status, is_readonly_rel, list_tree, list_workspace_manifest,
    mkdir_in_workspace, read_file, soft_delete_file, write_file,
    workspace_fs::{normalize_rel_path, resolve_checked, sha256_hex},
    run_skills, IndexStore, SkillsActionKind, StoreError,
};
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::services::ServeDir;
use tower::ServiceExt;

const MAX_DATASET_BYTES: u64 = 16 * 1024 * 1024;
const AUTH_MAX_FAILURES: u32 = 5;
const AUTH_MAX_TRACKED_IPS: usize = 4096;
const AUTH_WINDOW: Duration = Duration::from_secs(60);
const CAPTURE_HEADING: &str = "## 随手丢（待自动分拣）\n";

#[derive(Default)]
pub struct AuthLimiter {
    attempts: Mutex<HashMap<IpAddr, (u32, Instant)>>,
}

impl AuthLimiter {
    pub fn check_blocked(&self, ip: IpAddr) -> bool {
        let mut map = self.attempts.lock().unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();
        if let Some((count, since)) = map.get(&ip).copied() {
            if now.duration_since(since) >= AUTH_WINDOW {
                map.remove(&ip);
                return false;
            }
            return count >= AUTH_MAX_FAILURES;
        }
        false
    }

    pub fn record_failure(&self, ip: IpAddr) -> bool {
        let mut map = self.attempts.lock().unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();
        if map.len() >= 1024 {
            map.retain(|_, (_, since)| now.duration_since(*since) < AUTH_WINDOW);
        }
        if map.len() >= AUTH_MAX_TRACKED_IPS && !map.contains_key(&ip) {
            return true;
        }
        let entry = map.entry(ip).or_insert((0, now));
        if now.duration_since(entry.1) >= AUTH_WINDOW {
            *entry = (1, now);
        } else {
            entry.0 = entry.0.saturating_add(1);
        }
        entry.0 >= AUTH_MAX_FAILURES
    }

    pub fn clear(&self, ip: IpAddr) {
        let mut map = self.attempts.lock().unwrap_or_else(|e| e.into_inner());
        map.remove(&ip);
    }
}

#[derive(Clone)]
pub struct ApiState {
    pub workspace_root: PathBuf,
    pub db_path: PathBuf,
    pub api_token: Option<String>,
    pub bind_is_loopback: bool,
    pub allowed_origins: Vec<String>,
    pub datasets_dir: Option<PathBuf>,
    pub ui_dist_dir: Option<PathBuf>,
    pub read_only: bool,
    pub auth_limiter: Arc<AuthLimiter>,
}

impl ApiState {
    pub fn loopback_minimal(workspace_root: PathBuf, db_path: PathBuf) -> Self {
        Self {
            workspace_root,
            db_path,
            api_token: None,
            bind_is_loopback: true,
            allowed_origins: Vec::new(),
            datasets_dir: None,
            ui_dist_dir: None,
            read_only: false,
            auth_limiter: Arc::new(AuthLimiter::default()),
        }
    }
}

#[derive(Deserialize)]
pub struct BranchQuery {
    #[serde(default = "default_main")]
    pub branch: String,
}

#[derive(Deserialize)]
pub struct DiffQuery {
    #[serde(default = "default_canon_from")]
    pub from: String,
    #[serde(default = "default_main")]
    pub to: String,
}

fn default_canon_from() -> String {
    "canon_manga".into()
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
    #[serde(default)]
    pub mode: Option<tavernkit_core::CompileMode>,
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
    1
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
    /// Shorthand key registered under `archive_remotes` in workspace.yaml (e.g. "backup").
    pub remote: String,
    #[serde(default)]
    pub dry_run: bool,
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    code: Option<String>,
}

struct TempFileGuard(PathBuf);

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn err_resp(status: StatusCode, code: &str, msg: impl Into<String>) -> Response {
    (
        status,
        Json(ErrorBody {
            error: msg.into(),
            code: Some(code.to_string()),
        }),
    )
        .into_response()
}

fn store_err_response(e: StoreError) -> Response {
    let (status, code) = match e {
        StoreError::Forbidden(_) => (StatusCode::FORBIDDEN, "forbidden"),
        StoreError::NotFound(_) => (StatusCode::NOT_FOUND, "not_found"),
        StoreError::Conflict(_) => (StatusCode::CONFLICT, "conflict"),
        _ => (StatusCode::BAD_REQUEST, "bad_request"),
    };
    err_resp(status, code, e.to_string())
}

fn validate_identifier_segment(raw: &str, label: &str) -> Result<String, StoreError> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.contains('\0')
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed == "."
        || trimmed == ".."
    {
        return Err(StoreError::Forbidden(format!("invalid {label}: '{raw}'")));
    }
    Ok(trimmed.to_string())
}

fn resolve_proj(root: &Path, project: &str) -> Result<PathBuf, StoreError> {
    let key = validate_identifier_segment(project, "project id")?;
    let root_canon = fs::canonicalize(root)?;

    let check_inside = |cand: PathBuf| -> Result<Option<PathBuf>, StoreError> {
        if !cand.join("project.yaml").is_file() {
            return Ok(None);
        }
        let canon = fs::canonicalize(&cand)?;
        if !canon.starts_with(&root_canon) {
            return Err(StoreError::Forbidden("project path escapes workspace root".into()));
        }
        Ok(Some(canon))
    };

    if let Ok(manifest) = list_workspace_manifest(&root_canon) {
        for node in manifest.nodes {
            if node.id.eq_ignore_ascii_case(&key) {
                let (_, mut p) = resolve_checked(&root_canon, &node.path)?;
                if let Some(sub) = node.project_subpath {
                    let sub_clean = normalize_rel_path(&sub)?;
                    p = p.join(sub_clean);
                }
                if let Some(found) = check_inside(p)? {
                    return Ok(found);
                }
            }
        }
    }

    if let Some(found) = check_inside(root_canon.join(&key))? {
        return Ok(found);
    }

    let lore_root = root_canon.join("Lorebooks");
    if lore_root.is_dir() {
        for entry in walkdir::WalkDir::new(&lore_root)
            .max_depth(4)
            .into_iter()
            .flatten()
        {
            let p = entry.path();
            if p.is_dir()
                && p.file_name()
                    .and_then(|s| s.to_str())
                    .map(|s| s.eq_ignore_ascii_case(&key))
                    .unwrap_or(false)
            {
                if let Some(found) = check_inside(p.to_path_buf())? {
                    return Ok(found);
                }
            }
        }
    }

    Err(StoreError::NotFound(format!("project not found: {key}")))
}

fn token_matches_constant_time(provided: &str, expected: &str) -> bool {
    let a = Sha256::digest(provided.as_bytes());
    let b = Sha256::digest(expected.as_bytes());
    a.ct_eq(&b).into()
}

fn is_mutating_method(m: &Method) -> bool {
    matches!(*m, Method::POST | Method::PUT | Method::DELETE | Method::PATCH)
}

async fn auth_middleware(
    State(st): State<Arc<ApiState>>,
    headers: HeaderMap,
    req: Request,
    next: Next,
) -> Response {
    let path = req.uri().path();
    // Static SPA assets & health probe remain accessible so login UI and healthchecks work.
    if !path.starts_with("/api/") || path == "/api/v1/health" || req.method() == Method::OPTIONS {
        return next.run(req).await;
    }

    let expected_opt = st
        .api_token
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    // Fail-closed: non-loopback binds refuse API access without a configured token.
    if !st.bind_is_loopback && expected_opt.is_none() {
        return err_resp(
            StatusCode::SERVICE_UNAVAILABLE,
            "auth_misconfigured",
            "non-loopback server requires TAVERNKIT_API_TOKEN",
        );
    }

    if let Some(expected) = expected_opt {
        let client_ip = req
            .extensions()
            .get::<ConnectInfo<SocketAddr>>()
            .map(|c| c.0.ip())
            .unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST));

        if st.auth_limiter.check_blocked(client_ip) {
            let mut resp = err_resp(
                StatusCode::TOO_MANY_REQUESTS,
                "rate_limited",
                "too many failed authentication attempts; retry later",
            );
            resp.headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from_static("60"));
            return resp;
        }

        let bearer = headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.strip_prefix("Bearer "))
            .map(str::trim);
        let custom = headers
            .get("x-tavernkit-token")
            .and_then(|v| v.to_str().ok())
            .map(str::trim);

        let candidate = bearer.or(custom);
        let ok = candidate
            .map(|c| token_matches_constant_time(c, expected))
            .unwrap_or(false);

        if !ok {
            let blocked = st.auth_limiter.record_failure(client_ip);
            if blocked {
                let mut resp = err_resp(
                    StatusCode::TOO_MANY_REQUESTS,
                    "rate_limited",
                    "too many failed authentication attempts; retry later",
                );
                resp.headers_mut()
                    .insert(header::RETRY_AFTER, HeaderValue::from_static("60"));
                return resp;
            }
            return err_resp(
                StatusCode::UNAUTHORIZED,
                "unauthorized",
                "missing or invalid API token",
            );
        }
        st.auth_limiter.clear(client_ip);
    }

    if st.read_only && is_mutating_method(req.method()) {
        return err_resp(
            StatusCode::FORBIDDEN,
            "read_only",
            "server is running in read-only mode",
        );
    }

    next.run(req).await
}

fn build_cors_layer(allowed_origins: &[String]) -> CorsLayer {
    let parsed: Vec<HeaderValue> = allowed_origins
        .iter()
        .filter_map(|o| {
            let trimmed = o.trim();
            if trimmed.is_empty() || trimmed == "*" {
                None
            } else {
                HeaderValue::from_str(trimmed).ok()
            }
        })
        .collect();

    if parsed.is_empty() {
        // Explicit deny-all cross-origin policy (same-origin requests remain unaffected).
        CorsLayer::new()
    } else {
        CorsLayer::new()
            .allow_origin(AllowOrigin::list(parsed))
            .allow_methods([
                Method::GET,
                Method::POST,
                Method::PUT,
                Method::DELETE,
                Method::OPTIONS,
            ])
            .allow_headers([
                header::AUTHORIZATION,
                header::CONTENT_TYPE,
                header::HeaderName::from_static("x-tavernkit-token"),
            ])
    }
}

pub fn build_router(state: Arc<ApiState>) -> Router {
    let cors = build_cors_layer(&state.allowed_origins);
    let mut router = Router::new()
        .route("/api/v1/health", get(health))
        .route("/api/v1/openapi.json", get(openapi))
        .route("/api/v1/workspace", get(get_workspace))
        .route("/api/v1/projects", get(get_projects))
        .route("/api/v1/projects/{project}/branches", get(get_branches))
        .route("/api/v1/projects/{project}/entities", get(get_entities))
        .route("/api/v1/projects/{project}/check", get(get_check))
        .route("/api/v1/projects/{project}/locks", get(get_locks))
        .route("/api/v1/projects/{project}/build", post(post_build))
        .route("/api/v1/projects/{project}/diff", get(get_diff))
        .route(
            "/api/v1/projects/{project}/export-prompt",
            post(post_export_prompt),
        )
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
        .route("/api/v1/datasets", get(get_datasets))
        .route("/api/v1/datasets/{name}", get(get_dataset_content))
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
        .route("/api/v1/archive", post(post_archive));

    if let Some(ref ui_dir) = state.ui_dist_dir {
        if ui_dir.is_dir() {
            let ui_root = ui_dir.clone();
            router = router.fallback(move |req: Request| {
                let ui_root = ui_root.clone();
                async move { serve_spa_fallback(ui_root, req).await }
            });
        }
    } else {
        router = router.fallback(api_not_found_fallback);
    }

    router
        .layer(middleware::from_fn_with_state(state.clone(), auth_middleware))
        .layer(cors)
        .with_state(state)
}

async fn api_not_found_fallback(req: Request) -> Response {
    err_resp(
        StatusCode::NOT_FOUND,
        "not_found",
        &format!("route not found: {}", req.uri().path()),
    )
}

async fn serve_spa_fallback(ui_dir: PathBuf, req: Request) -> Response {
    let req_path = req.uri().path().to_string();
    if req_path.starts_with("/api/") {
        return err_resp(
            StatusCode::NOT_FOUND,
            "not_found",
            &format!("api route not found: {req_path}"),
        );
    }

    let is_read = matches!(*req.method(), Method::GET | Method::HEAD);
    let resp = ServeDir::new(&ui_dir).oneshot(req).await;
    match resp {
        Ok(r) if r.status() != StatusCode::NOT_FOUND => r.into_response(),
        _ if is_read => {
            let last_seg = req_path.rsplit('/').next().unwrap_or("");
            if last_seg.contains('.') {
                return err_resp(
                    StatusCode::NOT_FOUND,
                    "not_found",
                    &format!("static asset not found: {req_path}"),
                );
            }
            let index = ui_dir.join("index.html");
            match fs::read(&index) {
                Ok(bytes) => Response::builder()
                    .status(StatusCode::OK)
                    .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
                    .body(axum::body::Body::from(bytes))
                    .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response()),
                Err(_) => StatusCode::NOT_FOUND.into_response(),
            }
        }
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn health(State(st): State<Arc<ApiState>>) -> impl IntoResponse {
    Json(json!({
        "status": "ok",
        "service": "tavernkit-api",
        "version": env!("CARGO_PKG_VERSION"),
        "auth_enabled": st.api_token.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false),
        "read_only": st.read_only,
        "datasets_enabled": st.datasets_dir.as_ref().map(|d| d.is_dir()).unwrap_or(false),
        "ui_enabled": st.ui_dist_dir.as_ref().map(|d| d.is_dir()).unwrap_or(false),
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
            "/api/v1/projects/{project}/locks": { "get": { "summary": "Read lock ledger and current violations" } },
            "/api/v1/projects/{project}/build": { "post": { "summary": "Compile branch worldbook artifacts inside workspace" } },
            "/api/v1/projects/{project}/diff": { "get": { "summary": "Compare resolved entities between two branches" } },
            "/api/v1/projects/{project}/export-prompt": { "post": { "summary": "Export layer-filtered System Instruction Markdown + manifest.json" } },
            "/api/v1/projects/{project}/graph": { "get": { "summary": "Compute non-hardcoded graph JSON" } },
            "/api/v1/projects/{project}/live-book": {
                "get": { "summary": "Export LIVE_BOOK Markdown" },
                "put": { "summary": "Apply edited LIVE_BOOK back to atomic YAML" }
            },
            "/api/v1/projects/{project}/quick-notes": { "get": { "summary": "Read QUICK_NOTES.md" } },
            "/api/v1/projects/{project}/quick-notes/refresh": { "post": { "summary": "Losslessly refresh QUICK_NOTES.md" } },
            "/api/v1/projects/{project}/quick-notes/capture": { "post": { "summary": "Append quick note atomically to QUICK_NOTES.md" } },
            "/api/v1/datasets": { "get": { "summary": "List read-only JSON datasets from configured --datasets-dir" } },
            "/api/v1/datasets/{name}": { "get": { "summary": "Read one untrusted JSON dataset safely" } },
            "/api/v1/files/tree": { "get": { "summary": "Lazy-browse workspace directory tree (default depth=1)" } },
            "/api/v1/files/content": {
                "get": { "summary": "Read any allowed UTF-8 file in workspace with sha256 and write_state" },
                "put": { "summary": "Atomically write/create writable file (protects originals/, locks, secrets)" },
                "delete": { "summary": "Non-destructively soft-delete file into .runtime/trash/" }
            },
            "/api/v1/files/mkdir": { "post": { "summary": "Create directory inside workspace" } },
            "/api/v1/search": { "get": { "summary": "SQLite FTS5 search with safe query escaping" } },
            "/api/v1/index/rebuild": { "post": { "summary": "Rebuild SQLite FTS5 index for a project branch" } },
            "/api/v1/skills": { "get": { "summary": "List & verify all declared skills_sources" } },
            "/api/v1/skills/sync": { "post": { "summary": "Sync skills_sources to configured harness targets" } },
            "/api/v1/skills/verify": { "post": { "summary": "Verify all skills targets against upstream" } },
            "/api/v1/skills/update": { "post": { "summary": "Git pull --ff-only upstream skill repos, sync and verify" } },
            "/api/v1/git/status": { "get": { "summary": "Inspect root repo and git submodules status" } },
            "/api/v1/archive": { "post": { "summary": "Manually trigger one-way non-destructive rclone archive for registered remote key" } }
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
                "depends_on": n.depends_on,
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
    let pdir = match resolve_proj(&st.workspace_root, &project) {
        Ok(p) => p,
        Err(e) => return store_err_response(e),
    };
    (
        StatusCode::OK,
        Json(json!({ "project": project, "branches": list_branches(&pdir) })),
    )
        .into_response()
}

async fn get_entities(
    State(st): State<Arc<ApiState>>,
    AxumPath(project): AxumPath<String>,
    Query(q): Query<BranchQuery>,
) -> impl IntoResponse {
    let pdir = match resolve_proj(&st.workspace_root, &project) {
        Ok(p) => p,
        Err(e) => return store_err_response(e),
    };
    let root_canon = fs::canonicalize(&st.workspace_root).unwrap_or_else(|_| st.workspace_root.clone());
    match resolve_branch_entities(&pdir, &q.branch) {
        Ok((_proj, _br, ents)) => {
            let list: Vec<_> = ents
                .into_iter()
                .map(|e| {
                    let sources: Vec<String> = e
                        .sources
                        .iter()
                        .map(|s| {
                            s.strip_prefix(&root_canon)
                                .or_else(|_| s.strip_prefix(&st.workspace_root))
                                .unwrap_or(s)
                                .to_string_lossy()
                                .replace('\\', "/")
                        })
                        .collect();
                    json!({
                        "id": e.id,
                        "domain": e.domain,
                        "display_name": e.display_name,
                        "sources": sources,
                    })
                })
                .collect();
            (
                StatusCode::OK,
                Json(json!({ "project": project, "branch": q.branch, "count": list.len(), "entities": list })),
            )
                .into_response()
        }
        Err(e) => err_resp(StatusCode::BAD_REQUEST, "bad_request", e.to_string()),
    }
}

async fn get_check(
    State(st): State<Arc<ApiState>>,
    AxumPath(project): AxumPath<String>,
) -> impl IntoResponse {
    let pdir = match resolve_proj(&st.workspace_root, &project) {
        Ok(p) => p,
        Err(e) => return store_err_response(e),
    };
    match check_project(&pdir) {
        Ok(rep) => (StatusCode::OK, Json(json!(rep))).into_response(),
        Err(e) => err_resp(StatusCode::BAD_REQUEST, "bad_request", e.to_string()),
    }
}

async fn get_locks(
    State(st): State<Arc<ApiState>>,
    AxumPath(project): AxumPath<String>,
) -> impl IntoResponse {
    let pdir = match resolve_proj(&st.workspace_root, &project) {
        Ok(p) => p,
        Err(e) => return store_err_response(e),
    };
    let ledger = match load_lock_ledger(&pdir) {
        Ok(l) => l,
        Err(e) => return err_resp(StatusCode::BAD_REQUEST, "bad_request", e.to_string()),
    };
    let violations = match verify_locks(&pdir) {
        Ok(v) => v,
        Err(e) => return err_resp(StatusCode::BAD_REQUEST, "bad_request", e.to_string()),
    };
    (
        StatusCode::OK,
        Json(json!({
            "project": project,
            "ledger": ledger,
            "violations": violations,
        })),
    )
        .into_response()
}

async fn post_build(
    State(st): State<Arc<ApiState>>,
    AxumPath(project): AxumPath<String>,
    Json(body): Json<BuildBody>,
) -> impl IntoResponse {
    let pdir = match resolve_proj(&st.workspace_root, &project) {
        Ok(p) => p,
        Err(e) => return store_err_response(e),
    };
    let (rel_out, out_dir) = match resolve_checked(&st.workspace_root, &body.out) {
        Ok(pair) => pair,
        Err(e) => return store_err_response(e),
    };
    if is_readonly_rel(&rel_out)
        || rel_out
            .components()
            .any(|c| c.as_os_str().to_string_lossy().eq_ignore_ascii_case(".tavernkit"))
    {
        return err_resp(
            StatusCode::FORBIDDEN,
            "forbidden_output_dir",
            "build output cannot target protected originals/ or .tavernkit/ paths",
        );
    }
    let root_canon = fs::canonicalize(&st.workspace_root).unwrap_or_else(|_| st.workspace_root.clone());
    let mode = body.mode.unwrap_or(tavernkit_core::CompileMode::Layered);
    match tavernkit_core::build_branch_with_mode(&pdir, &body.branch, &out_dir, mode) {
        Ok(res) => (
            StatusCode::OK,
            Json(json!({
                "manifest": res.manifest,
                "mode": mode,
                "out_dir": res.out_dir.strip_prefix(&root_canon).unwrap_or(&res.out_dir).to_string_lossy().replace('\\', "/"),
            })),
        )
            .into_response(),
        Err(e) => err_resp(StatusCode::BAD_REQUEST, "bad_request", e.to_string()),
    }
}

async fn get_diff(
    State(st): State<Arc<ApiState>>,
    AxumPath(project): AxumPath<String>,
    Query(q): Query<DiffQuery>,
) -> impl IntoResponse {
    let pdir = match resolve_proj(&st.workspace_root, &project) {
        Ok(p) => p,
        Err(e) => return store_err_response(e),
    };
    match tavernkit_core::diff_branches(&pdir, &q.from, &q.to) {
        Ok(rep) => (StatusCode::OK, Json(json!(rep))).into_response(),
        Err(e) => err_resp(StatusCode::BAD_REQUEST, "bad_request", e.to_string()),
    }
}

async fn get_graph(
    State(st): State<Arc<ApiState>>,
    AxumPath(project): AxumPath<String>,
    Query(q): Query<BranchQuery>,
) -> impl IntoResponse {
    let pdir = match resolve_proj(&st.workspace_root, &project) {
        Ok(p) => p,
        Err(e) => return store_err_response(e),
    };
    match build_graph(&pdir, &q.branch) {
        Ok(g) => (StatusCode::OK, Json(json!(g))).into_response(),
        Err(e) => err_resp(StatusCode::BAD_REQUEST, "bad_request", e.to_string()),
    }
}

async fn get_live_book(
    State(st): State<Arc<ApiState>>,
    AxumPath(project): AxumPath<String>,
    Query(q): Query<BranchQuery>,
) -> impl IntoResponse {
    let pdir = match resolve_proj(&st.workspace_root, &project) {
        Ok(p) => p,
        Err(e) => return store_err_response(e),
    };
    match export_live_book(&pdir, &q.branch) {
        Ok(md) => (
            StatusCode::OK,
            Json(json!({ "branch": q.branch, "content": md })),
        )
            .into_response(),
        Err(e) => err_resp(StatusCode::BAD_REQUEST, "bad_request", e.to_string()),
    }
}

async fn put_live_book(
    State(st): State<Arc<ApiState>>,
    AxumPath(project): AxumPath<String>,
    Json(body): Json<LiveBookBody>,
) -> impl IntoResponse {
    let pdir = match resolve_proj(&st.workspace_root, &project) {
        Ok(p) => p,
        Err(e) => return store_err_response(e),
    };
    let tmp = pdir.join(format!(
        ".live_book_incoming_{}_{}.md",
        std::process::id(),
        Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    let _guard = TempFileGuard(tmp.clone());
    if let Err(e) = fs::write(&tmp, &body.content) {
        return err_resp(StatusCode::INTERNAL_SERVER_ERROR, "io_error", e.to_string());
    }
    match apply_live_book(&pdir, &tmp) {
        Ok(r) => (StatusCode::OK, Json(json!(r))).into_response(),
        Err(e) => {
            let msg = e.to_string();
            let (code, err_code) = if msg.contains("active lock") || msg.contains("forbidden") {
                (StatusCode::FORBIDDEN, "locked_or_forbidden")
            } else {
                (StatusCode::BAD_REQUEST, "bad_request")
            };
            err_resp(code, err_code, msg)
        }
    }
}

async fn get_quick_notes(
    State(st): State<Arc<ApiState>>,
    AxumPath(project): AxumPath<String>,
) -> impl IntoResponse {
    let pdir = match resolve_proj(&st.workspace_root, &project) {
        Ok(p) => p,
        Err(e) => return store_err_response(e),
    };
    let qn = pdir.join("QUICK_NOTES.md");
    if !qn.exists() {
        let _ = sync_quick_notes(&pdir, &qn);
    }
    match fs::read_to_string(&qn) {
        Ok(content) => (StatusCode::OK, Json(json!({ "content": content }))).into_response(),
        Err(e) => err_resp(StatusCode::NOT_FOUND, "not_found", e.to_string()),
    }
}

async fn post_quick_notes_refresh(
    State(st): State<Arc<ApiState>>,
    AxumPath(project): AxumPath<String>,
) -> impl IntoResponse {
    let pdir = match resolve_proj(&st.workspace_root, &project) {
        Ok(p) => p,
        Err(e) => return store_err_response(e),
    };
    let qn = pdir.join("QUICK_NOTES.md");
    match sync_quick_notes(&pdir, &qn) {
        Ok(res) => (StatusCode::OK, Json(json!(res))).into_response(),
        Err(e) => err_resp(StatusCode::BAD_REQUEST, "bad_request", e.to_string()),
    }
}

fn sanitize_capture_line(raw: &str) -> String {
    // Keep note content literal while preventing embedded lines from forging headings or lock directives.
    let mut s = raw.trim().replace("\r\n", "\n");
    let lower = s.to_ascii_lowercase();
    if lower.contains("@lock") || lower.contains("@end") || lower.contains("tavernkit:source") {
        s = s.replace("<!--", "&lt;!--");
    }
    s.replace('\n', "\n  ")
}

async fn post_capture(
    State(st): State<Arc<ApiState>>,
    AxumPath(project): AxumPath<String>,
    Json(body): Json<CaptureBody>,
) -> impl IntoResponse {
    let pdir = match resolve_proj(&st.workspace_root, &project) {
        Ok(p) => p,
        Err(e) => return store_err_response(e),
    };
    let sanitized = sanitize_capture_line(&body.text);
    if sanitized.is_empty() {
        return err_resp(StatusCode::BAD_REQUEST, "empty_note", "capture text cannot be empty");
    }
    let qn = pdir.join("QUICK_NOTES.md");
    if !qn.exists() {
        if let Err(e) = sync_quick_notes(&pdir, &qn) {
            return err_resp(StatusCode::BAD_REQUEST, "bad_request", e.to_string());
        }
    }
    let cur = match fs::read_to_string(&qn) {
        Ok(s) => s,
        Err(e) => return err_resp(StatusCode::INTERNAL_SERVER_ERROR, "io_error", e.to_string()),
    };
    if !cur.contains(CAPTURE_HEADING) {
        return err_resp(
            StatusCode::CONFLICT,
            "missing_capture_heading",
            "QUICK_NOTES.md is missing the expected capture section heading",
        );
    }
    let updated = cur.replacen(
        CAPTURE_HEADING,
        &format!("{CAPTURE_HEADING}- {sanitized}\n"),
        1,
    );
    let tmp = pdir.join(format!(
        ".quick_notes_tmp_{}_{}.md",
        std::process::id(),
        Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    let _guard = TempFileGuard(tmp.clone());
    if let Err(e) = fs::write(&tmp, &updated) {
        return err_resp(StatusCode::INTERNAL_SERVER_ERROR, "io_error", e.to_string());
    }
    if let Err(e) = fs::rename(&tmp, &qn) {
        return err_resp(StatusCode::INTERNAL_SERVER_ERROR, "io_error", e.to_string());
    }
    (
        StatusCode::OK,
        Json(json!({ "status": "captured", "untrusted_source": true })),
    )
        .into_response()
}

fn resolve_dataset_file(datasets_dir: &Path, name: &str) -> Result<(String, PathBuf), StoreError> {
    let seg = validate_identifier_segment(name, "dataset name")?;
    let fname = if seg.ends_with(".json") {
        seg
    } else {
        format!("{seg}.json")
    };
    if Path::new(&fname).components().count() != 1
        || !matches!(Path::new(&fname).components().next(), Some(Component::Normal(_)))
    {
        return Err(StoreError::Forbidden(format!("invalid dataset name: {name}")));
    }
    let root_canon = fs::canonicalize(datasets_dir)?;
    let cand = root_canon.join(&fname);
    if !cand.is_file() {
        return Err(StoreError::NotFound(format!("dataset not found: {fname}")));
    }
    let canon = fs::canonicalize(&cand)?;
    if !canon.starts_with(&root_canon) {
        return Err(StoreError::Forbidden("dataset symlink escapes datasets_dir".into()));
    }
    let stem = fname.trim_end_matches(".json").to_string();
    Ok((stem, canon))
}

async fn get_datasets(State(st): State<Arc<ApiState>>) -> impl IntoResponse {
    let Some(ref dir) = st.datasets_dir else {
        return (
            StatusCode::OK,
            Json(json!({ "enabled": false, "datasets": [] })),
        )
            .into_response();
    };
    if !dir.is_dir() {
        return (
            StatusCode::OK,
            Json(json!({ "enabled": false, "datasets": [] })),
        )
            .into_response();
    }
    let root_canon = match fs::canonicalize(dir) {
        Ok(p) => p,
        Err(e) => return err_resp(StatusCode::INTERNAL_SERVER_ERROR, "io_error", e.to_string()),
    };
    let mut items = Vec::new();
    if let Ok(rd) = fs::read_dir(&root_canon) {
        let mut entries: Vec<_> = rd.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let p = entry.path();
            if p.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let Ok(canon) = fs::canonicalize(&p) else {
                continue;
            };
            if !canon.starts_with(&root_canon) || !canon.is_file() {
                continue;
            }
            let Ok(meta) = fs::metadata(&canon) else {
                continue;
            };
            if meta.len() > MAX_DATASET_BYTES {
                continue;
            }
            let modified_at = meta
                .modified()
                .ok()
                .map(|t| DateTime::<Utc>::from(t).to_rfc3339());
            let sha = fs::read(&canon)
                .ok()
                .map(|b| sha256_hex(&b))
                .unwrap_or_default();
            let stem = p
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            items.push(json!({
                "name": stem,
                "filename": p.file_name().and_then(|s| s.to_str()).unwrap_or(""),
                "size_bytes": meta.len(),
                "modified_at": modified_at,
                "sha256": sha,
                "untrusted_source": true,
            }));
        }
    }
    (
        StatusCode::OK,
        Json(json!({ "enabled": true, "datasets": items })),
    )
        .into_response()
}

async fn get_dataset_content(
    State(st): State<Arc<ApiState>>,
    AxumPath(name): AxumPath<String>,
) -> impl IntoResponse {
    let Some(ref dir) = st.datasets_dir else {
        return err_resp(StatusCode::NOT_FOUND, "datasets_disabled", "datasets directory not configured");
    };
    let (stem, path) = match resolve_dataset_file(dir, &name) {
        Ok(pair) => pair,
        Err(e) => return store_err_response(e),
    };
    let meta = match fs::metadata(&path) {
        Ok(m) => m,
        Err(e) => return err_resp(StatusCode::INTERNAL_SERVER_ERROR, "io_error", e.to_string()),
    };
    if meta.len() > MAX_DATASET_BYTES {
        return err_resp(StatusCode::PAYLOAD_TOO_LARGE, "too_large", "dataset exceeds 16 MiB limit");
    }
    let bytes = match fs::read(&path) {
        Ok(b) => b,
        Err(e) => return err_resp(StatusCode::INTERNAL_SERVER_ERROR, "io_error", e.to_string()),
    };
    let data: serde_json::Value = match serde_json::from_slice(&bytes) {
        Ok(v) => v,
        Err(e) => return err_resp(StatusCode::BAD_REQUEST, "invalid_json", e.to_string()),
    };
    let modified_at = meta
        .modified()
        .ok()
        .map(|t| DateTime::<Utc>::from(t).to_rfc3339());
    let mut resp = (
        StatusCode::OK,
        Json(json!({
            "name": stem,
            "size_bytes": meta.len(),
            "modified_at": modified_at,
            "sha256": sha256_hex(&bytes),
            "untrusted_source": true,
            "data": data,
        })),
    )
        .into_response();
    resp.headers_mut().insert(
        header::HeaderName::from_static("x-content-source"),
        HeaderValue::from_static("untrusted-dataset"),
    );
    resp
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
    let pdir = match resolve_proj(&st.workspace_root, &body.project) {
        Ok(p) => p,
        Err(e) => return store_err_response(e),
    };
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
    let key = body.remote.trim();
    if key.is_empty() || key.contains(':') || key.contains('/') || key.contains("..") {
        return err_resp(
            StatusCode::FORBIDDEN,
            "unregistered_remote",
            "archive remote must be a registered key in workspace.yaml archive_remotes",
        );
    }
    let manifest = match list_workspace_manifest(&st.workspace_root) {
        Ok(m) => m,
        Err(e) => return store_err_response(e),
    };
    let Some(resolved_remote) = manifest
        .archive_remotes
        .get(key)
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.to_string())
    else {
        return err_resp(
            StatusCode::FORBIDDEN,
            "unregistered_remote",
            format!("remote key '{key}' is not registered in workspace.yaml archive_remotes"),
        );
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
    let pdir = match resolve_proj(&st.workspace_root, &project) {
        Ok(p) => p,
        Err(e) => return store_err_response(e),
    };
    let out_dir = match body.out_dir {
        Some(ref d) => match resolve_checked(&st.workspace_root, d) {
            Ok((rel, resolved)) => {
                if is_readonly_rel(&rel)
                    || rel
                        .components()
                        .any(|c| c.as_os_str().to_string_lossy().eq_ignore_ascii_case(".tavernkit"))
                {
                    return err_resp(
                        StatusCode::FORBIDDEN,
                        "forbidden_output_dir",
                        "export output cannot target protected originals/ or .tavernkit/ paths",
                    );
                }
                resolved
            }
            Err(e) => return store_err_response(e),
        },
        None => st.workspace_root.join(".runtime/prompt-exports").join(&project),
    };
    let safe_filename = match body.filename {
        Some(ref fname) => match validate_identifier_segment(fname, "filename") {
            Ok(f) => Some(f),
            Err(e) => return store_err_response(e),
        },
        None => None,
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
    let root_canon = fs::canonicalize(&st.workspace_root).unwrap_or_else(|_| st.workspace_root.clone());
    match export_system_prompt(&pdir, &opts, &out_dir, safe_filename.as_deref()) {
        Ok(res) => (
            StatusCode::OK,
            Json(json!({
                "out_file": res.out_file.strip_prefix(&root_canon).unwrap_or(&res.out_file).to_string_lossy().replace('\\', "/"),
                "manifest_file": res.manifest_file.strip_prefix(&root_canon).unwrap_or(&res.manifest_file).to_string_lossy().replace('\\', "/"),
                "manifest": res.manifest,
            })),
        )
            .into_response(),
        Err(e) => err_resp(StatusCode::BAD_REQUEST, "bad_request", e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use tempfile::tempdir;
    use tower::ServiceExt;

    fn make_workspace() -> tempfile::TempDir {
        let dir = tempdir().unwrap();
        let proj = dir.path().join("Lorebooks/sample");
        fs::create_dir_all(proj.join("entities/characters/hero")).unwrap();
        fs::create_dir_all(proj.join("branches")).unwrap();
        fs::write(
            dir.path().join("workspace.yaml"),
            r#"
workspace: demo
nodes:
  - id: sample
    path: Lorebooks/sample
    kind: work
    rating: sfw
archive_remotes:
  backup: "backup:demo"
"#,
        )
        .unwrap();
        fs::write(proj.join("project.yaml"), "name: sample\n").unwrap();
        fs::write(proj.join("branches/main.yaml"), "description: main\nstack:\n  - base\n").unwrap();
        fs::write(proj.join("entities/characters/hero/base.yaml"), "name: Hero\n").unwrap();
        fs::write(proj.join("QUICK_NOTES.md"), "# Quick Notes\n\n## 随手丢（待自动分拣）\n").unwrap();
        dir
    }

    #[tokio::test]
    async fn test_non_loopback_fail_closed_and_rate_limit() {
        let dir = make_workspace();
        let mut st = ApiState::loopback_minimal(dir.path().to_path_buf(), dir.path().join("db.sqlite"));
        st.bind_is_loopback = false;
        let app = build_router(Arc::new(st));

        let resp = app
            .oneshot(Request::builder().uri("/api/v1/projects").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::SERVICE_UNAVAILABLE);

        // Token auth + 5-failure rate limit -> 429
        let mut st2 = ApiState::loopback_minimal(dir.path().to_path_buf(), dir.path().join("db.sqlite"));
        st2.bind_is_loopback = false;
        st2.api_token = Some("super-secret-token".into());
        let app2 = build_router(Arc::new(st2));

        for i in 0..5 {
            let r = app2
                .clone()
                .oneshot(
                    Request::builder()
                        .uri("/api/v1/projects")
                        .header("authorization", "Bearer wrong")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            let expected = if i == 4 {
                StatusCode::TOO_MANY_REQUESTS
            } else {
                StatusCode::UNAUTHORIZED
            };
            assert_eq!(r.status(), expected, "attempt {i}");
        }
    }

    #[tokio::test]
    async fn test_cors_no_wildcard_and_path_traversal_guards() {
        let dir = make_workspace();
        let st = ApiState::loopback_minimal(dir.path().to_path_buf(), dir.path().join("db.sqlite"));
        let app = build_router(Arc::new(st));

        let cors_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/health")
                    .header("origin", "https://evil.example")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert!(cors_resp.headers().get("access-control-allow-origin").is_none());

        let trav_build = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/projects/sample/build")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"branch":"main","out":"../../escaped"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(trav_build.status(), StatusCode::FORBIDDEN);

        let trav_export = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/projects/sample/export-prompt")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"branch":"main","out_dir":"/tmp/evil_out"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(trav_export.status(), StatusCode::FORBIDDEN);

        let bad_remote = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/archive")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"remote":"arbitrary:bucket","dry_run":true}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bad_remote.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_capture_heading_required_and_datasets_and_locks() {
        let dir = make_workspace();
        let ds_dir = dir.path().join("datasets");
        fs::create_dir_all(&ds_dir).unwrap();
        fs::write(ds_dir.join("sample_metrics.json"), r#"{"rows":[1,2,3]}"#).unwrap();

        let mut st = ApiState::loopback_minimal(dir.path().to_path_buf(), dir.path().join("db.sqlite"));
        st.datasets_dir = Some(ds_dir);
        let app = build_router(Arc::new(st));

        // Capture succeeds when heading present
        let cap_ok = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/projects/sample/quick-notes/capture")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"text":"hello note"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(cap_ok.status(), StatusCode::OK);

        // Missing heading returns 409 instead of silent drop
        fs::write(dir.path().join("Lorebooks/sample/QUICK_NOTES.md"), "# No heading\n").unwrap();
        let cap_missing = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/projects/sample/quick-notes/capture")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"text":"hello note"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(cap_missing.status(), StatusCode::CONFLICT);

        // Datasets list & read + traversal blocked
        let ds_list = app
            .clone()
            .oneshot(Request::builder().uri("/api/v1/datasets").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(ds_list.status(), StatusCode::OK);

        let ds_read = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/datasets/sample_metrics")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ds_read.status(), StatusCode::OK);
        assert_eq!(
            ds_read.headers().get("x-content-source").and_then(|v| v.to_str().ok()),
            Some("untrusted-dataset")
        );

        let locks_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/projects/sample/locks")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(locks_resp.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_spa_fallback_returns_200_and_api_404_json() {
        let dir = make_workspace();
        let ui_dir = dir.path().join("ui-dist");
        fs::create_dir_all(ui_dir.join("assets")).unwrap();
        fs::write(ui_dir.join("index.html"), "<!doctype html><html><body>ok</body></html>").unwrap();
        fs::write(ui_dir.join("assets/app.js"), "console.log(1);").unwrap();

        let mut st = ApiState::loopback_minimal(dir.path().to_path_buf(), dir.path().join("db.sqlite"));
        st.ui_dist_dir = Some(ui_dir);
        let app = build_router(Arc::new(st));

        // Direct SPA route must return 200 OK HTML
        let spa = app
            .clone()
            .oneshot(Request::builder().uri("/entities").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(spa.status(), StatusCode::OK);
        assert_eq!(
            spa.headers().get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()),
            Some("text/html; charset=utf-8")
        );

        // Existing static asset returns 200
        let asset_ok = app
            .clone()
            .oneshot(Request::builder().uri("/assets/app.js").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(asset_ok.status(), StatusCode::OK);

        // Missing static asset stays 404 (never serves index.html)
        let asset_missing = app
            .clone()
            .oneshot(Request::builder().uri("/assets/missing.js").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(asset_missing.status(), StatusCode::NOT_FOUND);

        // Unknown /api/* route stays 404 JSON
        let api_missing = app
            .clone()
            .oneshot(Request::builder().uri("/api/v1/does-not-exist").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(api_missing.status(), StatusCode::NOT_FOUND);
        assert_eq!(
            api_missing.headers().get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()),
            Some("application/json")
        );
    }

    #[tokio::test]
    async fn test_protected_output_dirs_and_capture_sanitize_and_limiter_cap() {
        let dir = make_workspace();
        let st = ApiState::loopback_minimal(dir.path().to_path_buf(), dir.path().join("db.sqlite"));
        let app = build_router(Arc::new(st));

        for bad_out in ["Lorebooks/sample/originals", "Lorebooks/sample/.tavernkit"] {
            let r_build = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri("/api/v1/projects/sample/build")
                        .header("content-type", "application/json")
                        .body(Body::from(format!(r#"{{"branch":"main","out":"{bad_out}"}}"#)))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(r_build.status(), StatusCode::FORBIDDEN, "build {bad_out}");

            let r_exp = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri("/api/v1/projects/sample/export-prompt")
                        .header("content-type", "application/json")
                        .body(Body::from(format!(r#"{{"branch":"main","out_dir":"{bad_out}"}}"#)))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(r_exp.status(), StatusCode::FORBIDDEN, "export {bad_out}");
        }

        // Case/whitespace variations of lock/source directives must be neutralized
        for sample in [
            "<!--@lock:start(id=x)-->",
            "<!--  @LOCK:start(id=x) -->",
            "<!-- @end -->",
            "<!-- tavernkit:source=a.yaml -->",
        ] {
            let out = sanitize_capture_line(sample);
            assert!(!out.contains("<!--"), "unsanitized directive: {sample} -> {out}");
        }

        // AuthLimiter bounds tracked IP entries instead of growing without limit
        let limiter = AuthLimiter::default();
        for i in 0..(AUTH_MAX_TRACKED_IPS as u32 + 32) {
            let octets = i.to_be_bytes();
            let ip = IpAddr::V4(Ipv4Addr::new(10, octets[1], octets[2], octets[3]));
            let _ = limiter.record_failure(ip);
        }
        let tracked = limiter.attempts.lock().unwrap().len();
        assert!(tracked <= AUTH_MAX_TRACKED_IPS, "tracked={tracked}");
    }
}
