//! Transparent overlay window for character rendering (simplified)

use crate::utils::{Result, Error};
use std::sync::Arc;
use parking_lot::Mutex;
use tauri::AppHandle;

static OVERLAY_STATE: once_cell::sync::Lazy<Arc<Mutex<OverlayState>>> = once_cell::sync::Lazy::new(|| {
    Arc::new(Mutex::new(OverlayState::default()))
});

#[derive(Default)]
struct OverlayState {
    character_x: f32,
    character_y: f32,
    character_width: f32,
    character_height: f32,
    current_animation: String,
    current_frame: u32,
    is_visible: bool,
}

pub fn init_overlay_window(_app: &AppHandle) -> Result<()> {
    let mut state = OVERLAY_STATE.lock();
    state.character_x = 100.0;
    state.character_y = 100.0;
    state.character_width = 128.0;
    state.character_height = 128.0;
    state.current_animation = "idle".to_string();
    state.is_visible = true;
    Ok(())
}

pub fn update_character_position(x: f32, y: f32) {
    let mut state = OVERLAY_STATE.lock();
    state.character_x = x;
    state.character_y = y;
}

pub fn set_character_state(animation: &str) {
    let mut state = OVERLAY_STATE.lock();
    state.current_animation = animation.to_string();
    state.current_frame = 0;
}

pub fn get_character_bounds() -> (f32, f32, f32, f32) {
    let state = OVERLAY_STATE.lock();
    (state.character_x, state.character_y, state.character_width, state.character_height)
}

pub fn show_overlay() {
    let mut state = OVERLAY_STATE.lock();
    state.is_visible = true;
}

pub fn hide_overlay() {
    let mut state = OVERLAY_STATE.lock();
    state.is_visible = false;
}