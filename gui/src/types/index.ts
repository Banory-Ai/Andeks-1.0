// ==================== SEARCH ====================

export interface SearchResult {
  document: string
  snippet: string
  score: number
}

export interface SearchOptions {
  hybrid: boolean
  precise: boolean
  k: number
}

// ==================== INDEX ====================

export interface IndexInfo {
  document_count: number
  chunk_count: number
  hnsw_enabled: boolean
}

export interface IndexStats extends IndexInfo {
  index_size_mb: number
  pending_deltas: number
  deleted_docs: number
}

export interface SyncResult {
  added: number
  skipped: number
  deleted: number
}

// ==================== DOCUMENTS ====================

export interface DocumentInfo {
  path: string
  chunk_count: number
  last_modified?: number
  size?: number
}

export interface DocumentList {
  documents: DocumentInfo[]
  total: number
  page: number
  total_pages: number
}

export interface ImportResult {
  files_processed: number
  chunks_added: number
}

// ==================== WATCHER ====================

export interface WatcherStatus {
  running: boolean
  watchFolder: string | null
  files_watched: number
}

export interface WatcherEvent {
  time: string
  type: 'created' | 'deleted' | 'modified'
  filename: string
  path: string
}

// ==================== CONFIG ====================

export interface AppConfig {
  index_path: string | null
  watch_folder: string | null
  default_k: number
  hybrid_default: boolean
  auto_start_watcher: boolean
}

// ==================== UI ====================

export interface NavItem {
  id: string
  label: string
  icon: string
  path: string
}

export type View = 'search' | 'dashboard' | 'documents' | 'settings'
