use std::fs::{create_dir_all, write};
use tauri::{path::BaseDirectory, AppHandle, Manager};

#[tauri::command]
// File extension needed in arg filename!
pub fn store_recording(app: AppHandle, filename: &str, data: Vec<u8>) -> Result<(), String> {
    let dir_name = "loveletter";
    let dir_path = app
        .path()
        .resolve(dir_name, BaseDirectory::Audio)
        .map_err(|err| format!("Got DirPath Failed: {}", err))?;
    println!("🫡Got DirPath: {:?}", dir_path);

    // Create Dir Recursively
    create_dir_all(&dir_path).map_err(|err| format!("Create {:?} Failed: {}", dir_path, err))?;
    println!("🫡Created DirPath: {:?}", dir_path);

    // Got FilePath
    let file_path = dir_path.join(&filename);

    // Write data
    write(&file_path, data)
        .map_err(|err| format!("Wrote Data to {:?} Failed: {}", file_path, err))?;
    println!("🫡Wrote Data: {:?}", file_path);

    Ok(())
}
