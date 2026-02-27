use std::fs::{create_dir_all, read_to_string, OpenOptions};
use tauri::{path::BaseDirectory, AppHandle, Manager};

#[tauri::command]
pub async fn sayings_read(app: AppHandle) -> Result<Vec<String>, String> {
    let filename = "sayings.txt";
    let data_path = app
        .path()
        .resolve(filename, BaseDirectory::AppData)
        .map_err(|err| format!("Got Data Path Failed {}", err))?;
    if !data_path.exists() {
        if let Some(parent) = data_path.parent() {
            create_dir_all(parent).map_err(|err| format!("Created Directory Failed: {}", err))?;
        }
        let _ = OpenOptions::new()
            .write(true)
            .create(true)
            .open(&data_path)
            .map_err(|err| format!("Created File Failed: {}", err))?;
    }
    let content = read_to_string(data_path).map_err(|err| format!("Got Content Failed {}", err))?;
    let lines: Vec<String> = content
        .lines()
        .map(String::from)
        .filter(|s| !s.trim().is_empty())
        .collect();
    Ok(lines)
}

#[tauri::command]
pub async fn sayings_change() {}

#[tauri::command]
pub async fn sayings_add() {}
