pub mod build;
pub mod check;
pub mod diff;
pub mod graph;
pub mod live_book;
pub mod locks;
pub mod triage;
pub mod workspace_editor;
pub mod workspace_graph;
pub mod merge;
pub mod model;
pub mod prompt_export;
pub mod quick_notes;

pub use build::{
    build_branch, build_branch_with_mode, compile_branch_entries, BuildOutput, CompileMode,
};
pub use check::{
    check_composition_axioms, check_project, check_recursion_health, CheckIssue, CheckReport,
    Severity,
};
pub use diff::{diff_branches, BranchDiffItem, BranchDiffReport};
pub use graph::{build_graph, GraphData};
pub use live_book::{apply_live_book, export_live_book, LiveBookApplyResult};
pub use merge::{
    load_yaml_file, merge_values, resolve_branch_entities, resolve_branch_entities_with_filter,
    LayerFilter,
};
pub use model::{BranchConfig, EntityDoc, ProjectConfig, WorldInfoBook, WorldInfoEntry};
pub use prompt_export::{
    estimate_tokens, export_system_prompt, PromptExportManifest, PromptExportOptions,
    PromptExportOutput,
};
pub use quick_notes::{sync_quick_notes, QuickNotesSyncResult};
pub use locks::{
    consume_unlock_requests, load_lock_ledger, lock_target, unlock_target, verify_locks,
    LockEntry, LockKind, LockLedger, LockStatus, LockViolation,
};
pub use triage::{triage_notes, TriageItem, TriageReport, TriageVerdict};
pub use workspace_editor::{emit_editor_workspace, EmittedWorkspace};
pub use workspace_graph::{
    build_workspace_graph, check_workspace_links, WorkspaceCheckReport, WorkspaceGraphData,
};
