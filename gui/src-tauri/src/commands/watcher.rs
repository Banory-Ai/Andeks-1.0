use tauri::State;
use crate::state::AppState;
use std::path::PathBuf;

#[tauri::command]
pub async fn start_watcher(
    folder: String,
    state: State<'_, AppState>,
    app_handle: tauri::AppHandle
) -> Result<(), String> {
    let index_path = state.index_path.read().map_err(|e| e.to_string())?;
    let index_path = index_path.as_ref().ok_or("No index loaded")?.clone();
    
    let folder = PathBuf::from(folder);
    
    // Check if watcher is already running
    let running = state.watcher_running.read().map_err(|e| e.to_string())?;
    if *running {
        return Err("Watcher is already running".to_string());
    }

    // Start watcher in a separate task
    let handle = tokio::spawn(async move {
        if let Err(e) = crate::watcher::run_watcher(folder, index_path, app_handle).await {
            eprintln!("Watcher error: {}", e);
        }
    });

    let mut watcher_handle = state.watcher_handle.write().map_err(|e| e.to_string())?;
    *watcher_handle = Some(handle);

    let mut running = state.watcher_running.write().map_err(|e| e.to_string())?;
    *running = true;

    Ok(())
}

#[tauri::command]
pub async fn stop_watcher(state: State<'_, AppState>) -> Result<(), String> {
    let mut running = state.watcher_running.write().map_err(|e| e.to_string())?;
    *running = false;

    let mut handle = state.watcher_handle.write().map_err(|e| e.to_string())?;
    if let Some(h) = handle.take() {
        h.abort();
    }

    Ok(())
}

#[tauri::command]
pub fn is_watcher_running(state: State<'_, AppState>) -> Result<bool, String> {
    let running = state.watcher_running.read().map_err(|e| e.to_string())?;
    Ok(*running)
}
