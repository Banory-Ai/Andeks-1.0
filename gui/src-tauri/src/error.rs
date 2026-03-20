use std::fmt;

#[derive(Debug)]
pub enum AppError {
    IndexNotLoaded,
    InvalidPath(String),
    SearchError(String),
    IoError(String),
    WatchError(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::IndexNotLoaded => write!(f, "No index loaded"),
            AppError::InvalidPath(p) => write!(f, "Invalid path: {}", p),
            AppError::SearchError(e) => write!(f, "Search error: {}", e),
            AppError::IoError(e) => write!(f, "IO error: {}", e),
            AppError::WatchError(e) => write!(f, "Watcher error: {}", e),
        }
    }
}

impl std::error::Error for AppError {}

impl From<AppError> for String {
    fn from(e: AppError) -> Self {
        e.to_string()
    }
}
