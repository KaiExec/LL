#[path = "./invokes/store_recording.rs"]
mod store_recording;

#[path = "./invokes/timer.rs"]
mod timer;

#[path = "./invokes/sayings.rs"]
mod sayings;

use std::sync::atomic::AtomicBool;
use std::sync::Arc;
mod structure;
use structure::TimerState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .manage(TimerState {
            is_running: Arc::new(AtomicBool::new(false)),
        })
        .invoke_handler(tauri::generate_handler![
            store_recording::store_recording,
            timer::start_timer,
            timer::stop_timer,
            sayings::sayings_read,
            sayings::sayings_change,
            sayings::sayings_add
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
