//! Settings management

use crate::utils::{Result, Error, paths};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use parking_lot::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneralSettings {
    pub auto_start: bool,
    pub start_minimized: bool,
    pub check_updates: bool,
    pub language: String,
    pub theme: ThemeMode,
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self {
            auto_start: false,
            start_minimized: false,
            check_updates: true,
            language: "en".to_string(),
            theme: ThemeMode::System,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Light,
    Dark,
    System,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterSettings {
    pub active_pack: String,
    pub scale: f32,
    pub opacity: f32,
    pub show_name: bool,
    pub animation_speed: f32,
}

impl Default for CharacterSettings {
    fn default() -> Self {
        Self {
            active_pack: "mao_default".to_string(),
            scale: 1.0,
            opacity: 1.0,
            show_name: false,
            animation_speed: 1.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiSettings {
    pub default_provider: String,
    pub default_model: String,
    pub temperature: f32,
    pub max_tokens: Option<u32>,
    pub enable_streaming: bool,
    pub context_window: u32,
}

impl Default for AiSettings {
    fn default() -> Self {
        Self {
            default_provider: "ollama".to_string(),
            default_model: "llama3.2".to_string(),
            temperature: 0.7,
            max_tokens: Some(4096),
            enable_streaming: true,
            context_window: 8192,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InteractionSettings {
    pub follow_cursor: bool,
    pub follow_speed: f32,
    pub idle_timeout: u64,
    pub click_reaction: bool,
    pub autonomous_behavior: bool,
}

impl Default for InteractionSettings {
    fn default() -> Self {
        Self {
            follow_cursor: true,
            follow_speed: 1.0,
            idle_timeout: 30,
            click_reaction: true,
            autonomous_behavior: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodingSettings {
    pub auto_detect_ide: bool,
    pub include_workspace_context: bool,
    pub max_context_files: usize,
    pub preferred_language: String,
}

impl Default for CodingSettings {
    fn default() -> Self {
        Self {
            auto_detect_ide: true,
            include_workspace_context: true,
            max_context_files: 10,
            preferred_language: "rust".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedSettings {
    pub debug_mode: bool,
    pub log_level: String,
    pub hardware_acceleration: bool,
    pub vsync: bool,
}

impl Default for AdvancedSettings {
    fn default() -> Self {
        Self {
            debug_mode: false,
            log_level: "info".to_string(),
            hardware_acceleration: true,
            vsync: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub general: GeneralSettings,
    pub character: CharacterSettings,
    pub ai: AiSettings,
    pub interaction: InteractionSettings,
    pub coding: CodingSettings,
    pub advanced: AdvancedSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            general: GeneralSettings::default(),
            character: CharacterSettings::default(),
            ai: AiSettings::default(),
            interaction: InteractionSettings::default(),
            coding: CodingSettings::default(),
            advanced: AdvancedSettings::default(),
        }
    }
}

pub struct SettingsManager {
    settings: RwLock<Settings>,
    db_path: PathBuf,
}

impl SettingsManager {
    pub fn new() -> Result<Self> {
        let data_dir = paths::get_data_dir();
        std::fs::create_dir_all(&data_dir)?;
        let db_path = data_dir.join("settings.db");

        let mut manager = Self {
            settings: RwLock::new(Settings::default()),
            db_path,
        };
        manager.load()?;
        Ok(manager)
    }

    fn load(&mut self) -> Result<()> {
        let conn = rusqlite::Connection::open(&self.db_path)?;
        
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL,
                updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
            )"
        )?;

        let mut stmt = conn.prepare("SELECT key, value FROM settings")?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;

        let mut settings = Settings::default();
        for row in rows {
            let (key, value) = row?;
            if let Ok(json_value) = serde_json::from_str::<serde_json::Value>(&value) {
                Self::apply_setting(&mut settings, &key, json_value);
            }
        }

        *self.settings.write() = settings;
        Ok(())
    }

    fn apply_setting(settings: &mut Settings, key: &str, value: serde_json::Value) {
        let parts: Vec<&str> = key.split('.').collect();
        if parts.len() == 2 {
            match parts[0] {
                "general" => {
                    match parts[1] {
                        "auto_start" => settings.general.auto_start = value.as_bool().unwrap_or(false),
                        "start_minimized" => settings.general.start_minimized = value.as_bool().unwrap_or(false),
                        "check_updates" => settings.general.check_updates = value.as_bool().unwrap_or(true),
                        "language" => settings.general.language = value.as_str().unwrap_or("en").to_string(),
                        "theme" => settings.general.theme = match value.as_str() {
                            Some("light") => ThemeMode::Light,
                            Some("dark") => ThemeMode::Dark,
                            Some("system") => ThemeMode::System,
                            Some("custom") => ThemeMode::Custom,
                            _ => ThemeMode::System,
                        },
                        _ => {}
                    }
                }
                "character" => {
                    match parts[1] {
                        "active_pack" => settings.character.active_pack = value.as_str().unwrap_or("mao_default").to_string(),
                        "scale" => settings.character.scale = value.as_f64().unwrap_or(1.0) as f32,
                        "opacity" => settings.character.opacity = value.as_f64().unwrap_or(1.0) as f32,
                        "show_name" => settings.character.show_name = value.as_bool().unwrap_or(false),
                        "animation_speed" => settings.character.animation_speed = value.as_f64().unwrap_or(1.0) as f32,
                        _ => {}
                    }
                }
                "ai" => {
                    match parts[1] {
                        "default_provider" => settings.ai.default_provider = value.as_str().unwrap_or("ollama").to_string(),
                        "default_model" => settings.ai.default_model = value.as_str().unwrap_or("llama3.2").to_string(),
                        "temperature" => settings.ai.temperature = value.as_f64().unwrap_or(0.7) as f32,
                        "max_tokens" => settings.ai.max_tokens = value.as_u64().map(|v| v as u32),
                        "enable_streaming" => settings.ai.enable_streaming = value.as_bool().unwrap_or(true),
                        "context_window" => settings.ai.context_window = value.as_u64().unwrap_or(8192) as u32,
                        _ => {}
                    }
                }
                "interaction" => {
                    match parts[1] {
                        "follow_cursor" => settings.interaction.follow_cursor = value.as_bool().unwrap_or(true),
                        "follow_speed" => settings.interaction.follow_speed = value.as_f64().unwrap_or(1.0) as f32,
                        "idle_timeout" => settings.interaction.idle_timeout = value.as_u64().unwrap_or(30),
                        "click_reaction" => settings.interaction.click_reaction = value.as_bool().unwrap_or(true),
                        "autonomous_behavior" => settings.interaction.autonomous_behavior = value.as_bool().unwrap_or(true),
                        _ => {}
                    }
                }
                "coding" => {
                    match parts[1] {
                        "auto_detect_ide" => settings.coding.auto_detect_ide = value.as_bool().unwrap_or(true),
                        "include_workspace_context" => settings.coding.include_workspace_context = value.as_bool().unwrap_or(true),
                        "max_context_files" => settings.coding.max_context_files = value.as_u64().unwrap_or(10) as usize,
                        "preferred_language" => settings.coding.preferred_language = value.as_str().unwrap_or("rust").to_string(),
                        _ => {}
                    }
                }
                "advanced" => {
                    match parts[1] {
                        "debug_mode" => settings.advanced.debug_mode = value.as_bool().unwrap_or(false),
                        "log_level" => settings.advanced.log_level = value.as_str().unwrap_or("info").to_string(),
                        "hardware_acceleration" => settings.advanced.hardware_acceleration = value.as_bool().unwrap_or(true),
                        "vsync" => settings.advanced.vsync = value.as_bool().unwrap_or(true),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }

    pub fn get(&self) -> Settings {
        self.settings.read().clone()
    }

    pub fn get_value(&self, key: &str) -> Option<serde_json::Value> {
        let settings = self.settings.read();
        let parts: Vec<&str> = key.split('.').collect();
        if parts.len() == 2 {
            match parts[0] {
                "general" => Self::get_field(&settings.general, parts[1]),
                "character" => Self::get_field(&settings.character, parts[1]),
                "ai" => Self::get_field(&settings.ai, parts[1]),
                "interaction" => Self::get_field(&settings.interaction, parts[1]),
                "coding" => Self::get_field(&settings.coding, parts[1]),
                "advanced" => Self::get_field(&settings.advanced, parts[1]),
                _ => None,
            }
        } else {
            None
        }
    }

    fn get_field<T: Serialize>(obj: &T, field: &str) -> Option<serde_json::Value> {
        let value = serde_json::to_value(obj).ok()?;
        value.get(field).cloned()
    }

    pub fn set(&self, key: &str, value: serde_json::Value) -> Result<()> {
        let mut settings = self.settings.write();
        Self::apply_setting(&mut settings, key, value.clone());
        self.save_setting(key, &value)?;
        Ok(())
    }

    fn save_setting(&self, key: &str, value: &serde_json::Value) -> Result<()> {
        let conn = rusqlite::Connection::open(&self.db_path)?;
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value, updated_at) VALUES (?1, ?2, CURRENT_TIMESTAMP)",
            params![key, value.to_string()],
        )?;
        Ok(())
    }

    pub fn export(&self) -> Result<String> {
        let settings = self.settings.read();
        Ok(serde_json::to_string_pretty(&*settings)?)
    }

    pub fn import(&self, json: &str) -> Result<()> {
        let imported: Settings = serde_json::from_str(json)?;
        let mut settings = self.settings.write();
        *settings = imported.clone();

        let mut conn = rusqlite::Connection::open(&self.db_path)?;
        let tx = conn.transaction()?;
        for (key, value) in serde_json::to_value(&imported)?.as_object().unwrap() {
            if let Some(obj) = value.as_object() {
                for (sub_key, sub_value) in obj {
                    let full_key = format!("{}.{}", key, sub_key);
                    tx.execute(
                        "INSERT OR REPLACE INTO settings (key, value, updated_at) VALUES (?1, ?2, CURRENT_TIMESTAMP)",
                        params![full_key, sub_value.to_string()],
                    )?;
                }
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn reset_to_defaults(&self) -> Result<()> {
        let mut settings = self.settings.write();
        *settings = Settings::default();
        
        let conn = rusqlite::Connection::open(&self.db_path)?;
        conn.execute("DELETE FROM settings", [])?;
        Ok(())
    }
}

impl Default for SettingsManager {
    fn default() -> Self {
        Self::new().unwrap()
    }
}