use std::path::PathBuf;
use tauri::State;
use crate::state::AppState;
use crate::models::{DocumentInfo, DocumentList, ImportResult};

#[tauri::command]
pub async fn import_files(
    files: Vec<String>,
    state: State<'_, AppState>
) -> Result<ImportResult, String> {
    let index_path = state.index_path.read().map_err(|e| e.to_string())?;
    let index_path = index_path.as_ref().ok_or("No index loaded")?;

    let mut total_chunks = 0;

    for file in files {
        let path = PathBuf::from(&file);
        let extension = path.extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_lowercase())
            .unwrap_or_default();

        let entries = match extension.as_str() {
            "pdf" => lemantiq::import_pdf(&path),
            "docx" => lemantiq::import_docx(&path),
            "xlsx" => lemantiq::import_xlsx(&path),
            "txt" => lemantiq::import_txt(&path),
            _ => continue,
        }.map_err(|e| format!("Import failed for {}: {}", file, e))?;

        for entry in entries {
            lemantiq::append_delta(index_path, &entry)
                .map_err(|e| format!("Failed to append delta: {}", e))?;
            total_chunks += 1;
        }
    }

    Ok(ImportResult {
        files_processed: files.len(),
        chunks_added: total_chunks,
    })
}

#[tauri::command]
pub async fn delete_document(
    doc_path: String,
    state: State<'_, AppState>
) -> Result<(), String> {
    let index_path = state.index_path.read().map_err(|e| e.to_string())?;
    let index_path = index_path.as_ref().ok_or("No index loaded")?;

    let entry = lemantiq::index::DeltaEntry::Delete { doc: doc_path };
    lemantiq::append_delta(index_path, &entry)
        .map_err(|e| format!("Failed to delete document: {}", e))?;

    Ok(())
}

#[tauri::command]
pub fn list_documents(
    page: usize,
    limit: usize,
    filter: Option<String>,
    state: State<'_, AppState>
) -> Result<DocumentList, String> {
    let loaded = state.loaded_index.read().map_err(|e| e.to_string())?;
    let index = loaded.as_ref().ok_or("No index loaded")?;

    let filter_lower = filter.map(|f| f.to_lowercase());
    
    let filtered: Vec<(usize, &String)> = index.index.docs
        .iter()
        .enumerate()
        .filter(|(_, d)| {
            filter_lower.as_ref()
                .map(|f| d.to_lowercase().contains(f))
                .unwrap_or(true)
        })
        .collect();

    let total = filtered.len();
    let total_pages = (total + limit - 1) / limit;
    
    let docs: Vec<DocumentInfo> = filtered
        .into_iter()
        .skip(page * limit)
        .take(limit)
        .map(|(i, path)| {
            let chunk_count = index.index.docs
                .iter()
                .enumerate()
                .filter(|(j, _)| index.index.docs[*j] == *path)
                .count();
            
            DocumentInfo {
                path: path.clone(),
                chunk_count,
            }
        })
        .collect();

    Ok(DocumentList {
        documents: docs,
        total,
        page,
        total_pages,
    })
}

#[tauri::command]
pub async fn open_document(path: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &path])
            .spawn()
            .map_err(|e| format!("Failed to open document: {}", e))?;
    }
    
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&path)
            .spawn()
            .map_err(|e| format!("Failed to open document: {}", e))?;
    }
    
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&path)
            .spawn()
            .map_err(|e| format!("Failed to open document: {}", e))?;
    }

    Ok(())
}
