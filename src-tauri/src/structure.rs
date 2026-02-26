use std::sync::atomic::AtomicBool;
use std::sync::Arc;

pub struct TimerState {
    pub is_running: Arc<AtomicBool>,
}
