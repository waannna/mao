//! Common utilities and error types

use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Error, Debug)]
pub enum Error {
    #[error("Tauri error: {0}")]
    Tauri(#[from] tauri::Error),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Image error: {0}")]
    Image(#[from] image::ImageError),
    #[error("Windows API error: {0}")]
    Windows(#[from] windows::core::Error),
    #[error("Configuration error: {0}")]
    Config(String),
    #[error("Not found: {0}")]
    NotFound(String),
    #[error("Invalid state: {0}")]
    InvalidState(String),
}

impl serde::Serialize for Error {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.to_string().as_ref())
    }
}

pub mod constants {
    pub const APP_NAME: &str = "māo";
    pub const DEFAULT_WINDOW_WIDTH: u32 = 1920;
    pub const DEFAULT_WINDOW_HEIGHT: u32 = 1080;
    pub const CHARACTER_DEFAULT_SIZE: u32 = 128;
    pub const ANIMATION_TARGET_FPS: u32 = 60;
    pub const IDLE_THRESHOLD_SECS: u64 = 30;
    pub const MAX_MEMORY_ENTRIES: usize = 10000;
}

pub mod paths {
    use directories::ProjectDirs;
    use std::path::PathBuf;

    pub fn get_data_dir() -> PathBuf {
        ProjectDirs::from("com", "mao", "mao")
            .map(|dirs| dirs.data_dir().to_path_buf())
            .unwrap_or_else(|| std::env::current_dir().unwrap().join("data"))
    }

    pub fn get_config_dir() -> PathBuf {
        ProjectDirs::from("com", "mao", "mao")
            .map(|dirs| dirs.config_dir().to_path_buf())
            .unwrap_or_else(|| std::env::current_dir().unwrap().join("config"))
    }

    pub fn get_assets_dir() -> PathBuf {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .map(|p| p.join("assets"))
            .unwrap_or_else(|| std::env::current_dir().unwrap().join("assets"))
    }
}