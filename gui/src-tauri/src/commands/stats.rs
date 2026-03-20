use tauri::State;
use crate::state::AppState;
use crate::models::IndexStats;

#[tauri::command]
pub fn get_index_stats(state: State<'_, AppState>) -> Result<IndexStats, String> {
    let loaded = state.loaded_index.read().map_err(|e| e.to_string())?;
    let index = loaded.as_ref().ok_or("No index loaded")?;

    let index_path = state.index_path.read().map_err(|e| e.to_string())?;
    let metadata = std::fs::metadata(index_path.as_ref().unwrap())
        .map_err(|e| format!("Failed to read index metadata: {}", e))?;

    // Count delta entries
    let delta_path = index_path.as_ref().unwrap().with_extension("lemantiq.delta");
    let pending_deltas = if delta_path.exists() {
        // Rough estimate based on file size (each delta entry is ~100-500 bytes)
        let delta_size = std::fs::metadata(&delta_path)
            .map(|m| m.len())
            .unwrap_or(0);
        (delta_size / 200) as usize
    } else {
        0
    };

    Ok(IndexStats {
        total_documents: index.index.docs.len(),
        total_chunks: index.index.chunks.len(),
        index_size_mb: metadata.len() as f64 / 1_048_576.0,
        hnsw_enabled: index.hnsw.is_some(),
        pending_deltas,
        deleted_docs: index.deleted_docs.len(),
    })
}
