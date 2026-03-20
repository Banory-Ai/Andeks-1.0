use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use lemantiq::LoadedIndex;

pub struct AppState {
    pub index_path: RwLock<Option<PathBuf>>,
    pub loaded_index: RwLock<Option<Arc<LoadedIndex>>>,
    pub config: RwLock<AppConfig>,
    pub watcher_handle: RwLock<Option<tokio::task::JoinHandle<()>>>,
    pub watcher_running: RwLock<bool>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AppConfig {
    pub index_path: Option<PathBuf>,
    pub watch_folder: Option<PathBuf>,
    pub default_k: usize,
    pub hybrid_default: bool,
    pub auto_start_watcher: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            index_path: None,
            watch_folder: None,
            default_k: 10,
            hybrid_default: true,
            auto_start_watcher: false,
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            index_path: RwLock::new(None),
            loaded_index: RwLock::new(None),
            config: RwLock::new(AppConfig::default()),
            watcher_handle: RwLock::new(None),
            watcher_running: RwLock::new(false),
        }
    }
}
