use crate::structure::TimerState;
use serde::Serialize;
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Emitter};
use tokio::time::{self, Duration};

#[derive(Serialize, Clone)]
struct TimerPayload {
    seconds_remain: u32,
}

#[tauri::command]
pub async fn start_timer(
    app: AppHandle,
    total_seconds: u32,
    state: tauri::State<'_, TimerState>,
) -> Result<(), String> {
    state.is_running.store(true, Ordering::SeqCst);
    let is_running = state.is_running.clone();
    tauri::async_runtime::spawn(async move {
        let mut interval = time::interval(Duration::from_secs(1));
        let mut delta_time = 0;

        while delta_time < total_seconds && is_running.load(Ordering::SeqCst) {
            interval.tick().await;
            delta_time += 1;
            app.emit(
                "timer-tick",
                TimerPayload {
                    seconds_remain: total_seconds - delta_time,
                },
            )
            .unwrap();
        }
        if is_running.load(Ordering::SeqCst) {
            use tauri_plugin_notification::NotificationExt;
            app.notification()
                .builder()
                .title("计时结束")
                .body("时间到了！")
                .show()
                .unwrap();
        }
        app.emit("timer-finished", ()).unwrap();
        is_running.store(false, Ordering::SeqCst);
    });
    Ok(())
}

#[tauri::command]
pub fn stop_timer(state: tauri::State<'_, TimerState>) -> Result<(), String> {
    state.is_running.store(false, Ordering::SeqCst);
    Ok(())
}
