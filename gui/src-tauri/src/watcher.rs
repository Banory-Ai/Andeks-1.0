use notify::{Config, Event, RecursiveMode, Watcher};
use std::path::PathBuf;
use std::time::Duration;
use tauri::Manager;

pub async fn run_watcher(
    folder: PathBuf,
    index_path: PathBuf,
    app_handle: tauri::AppHandle,
) -> anyhow::Result<()> {
    let (tx, mut rx) = tokio::sync::mpsc::channel(100);

    let mut watcher = notify::recommended_watcher(move |res: Result<Event, notify::Error>| {
        if let Ok(event) = res {
            let _ = tx.try_send(event);
        }
    })?;

    watcher.watch(&folder, RecursiveMode::Recursive)?;

    loop {
        tokio::select! {
            Some(event) = rx.recv() => {
                handle_event(event, &index_path, &app_handle).await?;
            }
            _ = tokio::time::sleep(Duration::from_millis(100)) => {
                // Check if we should stop
                // This is handled by the command aborting the task
            }
        }
    }
}

async fn handle_event(
    event: Event,
    index_path: &PathBuf,
    app_handle: &tauri::AppHandle,
) -> anyhow::Result<()> {
    use notify::EventKind;

    match event.kind {
        EventKind::Create(_) => {
            for path in &event.paths {
                if is_supported_file(path) {
                    // Import file
                    if let Err(e) = import_file(path, index_path).await {
                        eprintln!("Failed to import {}: {}", path.display(), e);
                    } else {
                        // Emit event to frontend
                        app_handle.emit("watcher:file-created", path.to_string_lossy().to_string())?;
                    }
                }
            }
        }
        EventKind::Remove(_) => {
            for path in &event.paths {
                if is_supported_file(path) {
                    // Delete from index
                    let entry = lemantiq::index::DeltaEntry::Delete { 
                        doc: path.to_string_lossy().to_string() 
                    };
                    if let Err(e) = lemantiq::append_delta(index_path, &entry) {
                        eprintln!("Failed to delete {}: {}", path.display(), e);
                    } else {
                        app_handle.emit("watcher:file-removed", path.to_string_lossy().to_string())?;
                    }
                }
            }
        }
        _ => {}
    }

    Ok(())
}

fn is_supported_file(path: &PathBuf) -> bool {
    let ext = path.extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();
    
    matches!(ext.as_str(), "pdf" | "docx" | "xlsx" | "txt")
}

async fn import_file(path: &PathBuf, index_path: &PathBuf) -> anyhow::Result<()> {
    let extension = path.extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();

    let entries = match extension.as_str() {
        "pdf" => lemantiq::import_pdf(path),
        "docx" => lemantiq::import_docx(path),
        "xlsx" => lemantiq::import_xlsx(path),
        "txt" => lemantiq::import_txt(path),
        _ => return Ok(()),
    }?;

    for entry in entries {
        lemantiq::append_delta(index_path, &entry)?;
    }

    Ok(())
}
