use tauri::State;
use crate::state::AppState;
use crate::models::{SearchResultDto, SearchOptions};

#[tauri::command]
pub async fn search(
    query: String,
    hybrid: bool,
    _precise: bool,
    k: usize,
    state: State<'_, AppState>
) -> Result<Vec<SearchResultDto>, String> {
    let loaded = state.loaded_index.read().map_err(|e| e.to_string())?;
    let index = loaded.as_ref().ok_or("No index loaded")?;

    // Generate embedding for query
    let query_embedding = lemantiq::embed::embed(&query)
        .map_err(|e| format!("Failed to encode query: {}", e))?;

    let results: Vec<lemantiq::search::SearchResult> = if hybrid {
        index.search_hybrid(query_embedding, &query, k)
    } else {
        index.search(query_embedding, k)
    };

    let dtos: Vec<SearchResultDto> = results
        .into_iter()
        .map(|r| SearchResultDto {
            document: r.document,
            snippet: r.snippet,
            score: r.score,
        })
        .collect();

    Ok(dtos)
}

#[tauri::command]
pub async fn get_search_suggestions(
    _partial: String,
    _state: State<'_, AppState>
) -> Result<Vec<String>, String> {
    // TODO: Implement autocomplete based on indexed terms
    Ok(vec![])
}
