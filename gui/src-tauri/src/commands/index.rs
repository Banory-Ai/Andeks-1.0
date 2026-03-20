use std::path::PathBuf;
use tauri::State;
use crate::state::AppState;
use crate::models::{IndexInfo, SyncResult};

#[tauri::command]
pub async fn load_index(
    path: String,
    state: State<'_, AppState>
) -> Result<IndexInfo, String> {
    let path = PathBuf::from(&path);
    
    let loaded = lemantiq::LoadedIndex::load(&path)
        .map_err(|e| format!("Failed to load index: {}", e))?;
    
    let info = IndexInfo {
        document_count: loaded.index.docs.len(),
        chunk_count: loaded.index.chunks.len(),
        hnsw_enabled: loaded.hnsw.is_some(),
    };

    let mut state_index = state.loaded_index.write().map_err(|e| e.to_string())?;
    *state_index = Some(std::sync::Arc::new(loaded));

    let mut state_path = state.index_path.write().map_err(|e| e.to_string())?;
    *state_path = Some(path);

    Ok(info)
}

#[tauri::command]
pub async fn create_index_from_folder(
    _folder: String,
    _output: String,
    _state: State<'_, AppState>
) -> Result<String, String> {
    // TODO: Implement folder indexing with progress
    Ok("Index created".to_string())
}

#[tauri::command]
pub async fn sync_folder(
    folder: String,
    state: State<'_, AppState>
) -> Result<SyncResult, String> {
    let index_path = state.index_path.read().map_err(|e| e.to_string())?;
    let index_path = index_path.as_ref().ok_or("No index loaded")?;

    let (added, skipped, deleted) = lemantiq::sync_directory(
        PathBuf::from(folder),
        index_path
    ).map_err(|e| format!("Sync failed: {}", e))?;

    // Reload index after sync
    let loaded = lemantiq::LoadedIndex::load(index_path)
        .map_err(|e| format!("Failed to reload index: {}", e))?;
    
    let mut state_index = state.loaded_index.write().map_err(|e| e.to_string())?;
    *state_index = Some(std::sync::Arc::new(loaded));

    Ok(SyncResult { added, skipped, deleted })
}

#[tauri::command]
pub async fn consolidate_index(state: State<'_, AppState>) -> Result<(), String> {
    let index_path = state.index_path.read().map_err(|e| e.to_string())?;
    let index_path = index_path.as_ref().ok_or("No index loaded")?;

    lemantiq::consolidate_index(index_path)
        .map_err(|e| format!("Consolidation failed: {}", e))?;

    // Reload index after consolidation
    let loaded = lemantiq::LoadedIndex::load(index_path)
        .map_err(|e| format!("Failed to reload index: {}", e))?;
    
    let mut state_index = state.loaded_index.write().map_err(|e| e.to_string())?;
    *state_index = Some(std::sync::Arc::new(loaded));

    Ok(())
}
