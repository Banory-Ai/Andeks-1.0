use tauri::State;
use crate::state::AppState;
use crate::models::AppConfigDto;
use std::path::PathBuf;

#[tauri::command]
pub fn get_config(state: State<'_, AppState>) -> Result<AppConfigDto, String> {
    let config = state.config.read().map_err(|e| e.to_string())?;
    
    Ok(AppConfigDto {
        index_path: config.index_path.as_ref().map(|p| p.to_string_lossy().to_string()),
        watch_folder: config.watch_folder.as_ref().map(|p| p.to_string_lossy().to_string()),
        default_k: config.default_k,
        hybrid_default: config.hybrid_default,
        auto_start_watcher: config.auto_start_watcher,
    })
}

#[tauri::command]
pub fn save_config(
    config: AppConfigDto,
    state: State<'_, AppState>
) -> Result<(), String> {
    let mut cfg = state.config.write().map_err(|e| e.to_string())?;
    
    cfg.index_path = config.index_path.map(PathBuf::from);
    cfg.watch_folder = config.watch_folder.map(PathBuf::from);
    cfg.default_k = config.default_k;
    cfg.hybrid_default = config.hybrid_default;
    cfg.auto_start_watcher = config.auto_start_watcher;

    // TODO: Persist to file
    
    Ok(())
}
