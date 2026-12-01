//! Tauri command handlers

use crate::utils::{Result, Error};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, WebviewWindow};

#[tauri::command]
pub async fn ping() -> Result<String> {
    Ok("pong".to_string())
}

#[tauri::command]
pub async fn get_version() -> Result<String> {
    Ok(env!("CARGO_PKG_VERSION").to_string())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowControlRequest {
    pub action: WindowAction,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WindowAction {
    Minimize,
    Maximize,
    Unmaximize,
    Close,
    Hide,
    Show,
    SetAlwaysOnTop { always_on_top: bool },
    SetIgnoreCursorEvents { ignore: bool },
}

#[tauri::command]
pub async fn window_control(
    app: AppHandle,
    request: WindowControlRequest,
) -> Result<()> {
    let window = app.get_webview_window("main").ok_or(Error::NotFound("main window".to_string()))?;

    match request.action {
        WindowAction::Minimize => window.minimize()?,
        WindowAction::Maximize => window.maximize()?,
        WindowAction::Unmaximize => window.unmaximize()?,
        WindowAction::Close => window.close()?,
        WindowAction::Hide => window.hide()?,
        WindowAction::Show => window.show()?,
        WindowAction::SetAlwaysOnTop { always_on_top } => window.set_always_on_top(always_on_top)?,
        WindowAction::SetIgnoreCursorEvents { ignore } => window.set_ignore_cursor_events(ignore)?,
    }
    Ok(())
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterSpawnRequest {
    pub pack_id: Option<String>,
    pub x: Option<f64>,
    pub y: Option<f64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterBounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[tauri::command]
pub async fn character_spawn(
    _app: AppHandle,
    request: CharacterSpawnRequest,
) -> Result<CharacterBounds> {
    // TODO: Implement character spawning via overlay
    Ok(CharacterBounds {
        x: request.x.unwrap_or(100.0),
        y: request.y.unwrap_or(100.0),
        width: 128.0,
        height: 128.0,
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterMoveRequest {
    pub x: f64,
    pub y: f64,
    pub animate: Option<bool>,
}

#[tauri::command]
pub async fn character_move(
    _app: AppHandle,
    request: CharacterMoveRequest,
) -> Result<CharacterBounds> {
    // TODO: Implement character movement via overlay
    Ok(CharacterBounds {
        x: request.x,
        y: request.y,
        width: 128.0,
        height: 128.0,
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterStateRequest {
    pub state: String,
}

#[tauri::command]
pub async fn character_set_state(
    _app: AppHandle,
    request: CharacterStateRequest,
) -> Result<String> {
    // TODO: Implement state change via overlay
    Ok(format!("State set to: {}", request.state))
}

#[tauri::command]
pub async fn character_get_bounds(_app: AppHandle) -> Result<CharacterBounds> {
    // TODO: Get actual bounds from overlay
    Ok(CharacterBounds {
        x: 100.0,
        y: 100.0,
        width: 128.0,
        height: 128.0,
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiChatRequest {
    pub message: String,
    pub conversation_id: Option<String>,
    pub model: Option<String>,
    pub stream: Option<bool>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiChatResponse {
    pub conversation_id: String,
    pub message: String,
    pub done: bool,
}

#[tauri::command]
pub async fn ai_chat(
    _app: AppHandle,
    request: AiChatRequest,
) -> Result<AiChatResponse> {
    // TODO: Implement AI chat
    Ok(AiChatResponse {
        conversation_id: uuid::Uuid::new_v4().to_string(),
        message: format!("Echo: {}", request.message),
        done: true,
    })
}

#[tauri::command]
pub async fn ai_list_models(_app: AppHandle) -> Result<Vec<String>> {
    // TODO: Implement model listing
    Ok(vec!["llama3.2".to_string(), "mistral".to_string()])
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiSetProviderRequest {
    pub provider: String,
    pub config: serde_json::Value,
}

#[tauri::command]
pub async fn ai_set_provider(
    _app: AppHandle,
    _request: AiSetProviderRequest,
) -> Result<String> {
    Ok("Provider set".to_string())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsGetRequest {
    pub key: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsValue {
    pub key: String,
    pub value: serde_json::Value,
}

#[tauri::command]
pub async fn settings_get(
    _app: AppHandle,
    request: SettingsGetRequest,
) -> Result<SettingsValue> {
    // TODO: Implement settings get
    Ok(SettingsValue {
        key: request.key,
        value: serde_json::Value::Null,
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsSetRequest {
    pub key: String,
    pub value: serde_json::Value,
}

#[tauri::command]
pub async fn settings_set(
    _app: AppHandle,
    _request: SettingsSetRequest,
) -> Result<String> {
    Ok("Setting saved".to_string())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InteractionConfig {
    pub follow_cursor: bool,
    pub follow_speed: f32,
    pub idle_timeout: u64,
    pub click_reaction: bool,
}

#[tauri::command]
pub async fn interaction_get_config(_app: AppHandle) -> Result<InteractionConfig> {
    Ok(InteractionConfig {
        follow_cursor: true,
        follow_speed: 1.0,
        idle_timeout: 30,
        click_reaction: true,
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InteractionSetConfigRequest {
    pub follow_cursor: Option<bool>,
    pub follow_speed: Option<f32>,
    pub idle_timeout: Option<u64>,
    pub click_reaction: Option<bool>,
}

#[tauri::command]
pub async fn interaction_set_config(
    _app: AppHandle,
    _request: InteractionSetConfigRequest,
) -> Result<String> {
    Ok("Interaction config updated".to_string())
}