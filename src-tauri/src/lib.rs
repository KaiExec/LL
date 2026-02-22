#[path = "./invokes/store_recording.rs"]
mod store_recording;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![store_recording::store_recording])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
