use crate::structure::TimerState;
use serde::{Deserialize, Serialize};
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Emitter};
use tokio::time::{self, Duration};
use ts_rs::TS;

#[derive(Serialize, Clone)]
struct TimerPayload {
    seconds_payload: u32,
}

#[derive(TS, Serialize, Deserialize)]
#[ts(export, export_to = "../../src/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum TimerMode {
    CountDown,
    CountUp,
}

#[tauri::command]
pub async fn start_timer(
    app: AppHandle,
    base_seconds: u32,
    state: tauri::State<'_, TimerState>,
    mode: TimerMode,
) -> Result<(), String> {
    state.is_running.store(true, Ordering::SeqCst);
    let is_running = state.is_running.clone();
    let mut interval = time::interval(Duration::from_secs(1));
    let mut delta_time = 0;
    tauri::async_runtime::spawn(async move {
        match mode {
            TimerMode::CountDown => {
                while delta_time < base_seconds && is_running.load(Ordering::SeqCst) {
                    interval.tick().await;
                    delta_time += 1;
                    app.emit(
                        "timer-tick",
                        TimerPayload {
                            seconds_payload: base_seconds - delta_time,
                        },
                    )
                    .unwrap();
                }
                if is_running.load(Ordering::SeqCst) && base_seconds != 0 {
                    use tauri_plugin_notification::NotificationExt;
                    app.notification()
                        .builder()
                        .title("It's Time!")
                        .body("Time Over")
                        .show()
                        .unwrap();
                }
                app.emit("timer-finished", ()).unwrap();
                is_running.store(false, Ordering::SeqCst);
            }
            TimerMode::CountUp => {
                while is_running.load(Ordering::SeqCst) {
                    interval.tick().await;
                    delta_time += 1;
                    app.emit(
                        "timer-tick",
                        TimerPayload {
                            seconds_payload: base_seconds + delta_time,
                        },
                    )
                    .unwrap();
                }
            }
        }
    });
    Ok(())
}

#[tauri::command]
pub fn stop_timer(state: tauri::State<'_, TimerState>) -> Result<(), String> {
    state.is_running.store(false, Ordering::SeqCst);
    Ok(())
}
