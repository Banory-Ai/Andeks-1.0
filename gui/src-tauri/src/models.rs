use serde::{Deserialize, Serialize};

// ==================== SEARCH ====================

#[derive(Debug, Serialize)]
pub struct SearchResultDto {
    pub document: String,
    pub snippet: String,
    pub score: f32,
}

#[derive(Debug, Deserialize)]
pub struct SearchOptions {
    pub hybrid: bool,
    pub precise: bool,
    pub k: usize,
}

// ==================== INDEX ====================

#[derive(Debug, Serialize)]
pub struct IndexInfo {
    pub document_count: usize,
    pub chunk_count: usize,
    pub hnsw_enabled: bool,
}

#[derive(Debug, Serialize)]
pub struct IndexStats {
    pub total_documents: usize,
    pub total_chunks: usize,
    pub index_size_mb: f64,
    pub hnsw_enabled: bool,
    pub pending_deltas: usize,
    pub deleted_docs: usize,
}

#[derive(Debug, Serialize)]
pub struct SyncResult {
    pub added: usize,
    pub skipped: usize,
    pub deleted: usize,
}

// ==================== DOCUMENTS ====================

#[derive(Debug, Serialize)]
pub struct DocumentInfo {
    pub path: String,
    pub chunk_count: usize,
}

#[derive(Debug, Serialize)]
pub struct DocumentList {
    pub documents: Vec<DocumentInfo>,
    pub total: usize,
    pub page: usize,
    pub total_pages: usize,
}

#[derive(Debug, Serialize)]
pub struct ImportResult {
    pub files_processed: usize,
    pub chunks_added: usize,
}

// ==================== WATCHER ====================

#[derive(Debug, Serialize)]
pub struct WatcherStatus {
    pub running: bool,
    pub watch_folder: Option<String>,
    pub files_watched: usize,
}

// ==================== CONFIG ====================

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AppConfigDto {
    pub index_path: Option<String>,
    pub watch_folder: Option<String>,
    pub default_k: usize,
    pub hybrid_default: bool,
    pub auto_start_watcher: bool,
}
