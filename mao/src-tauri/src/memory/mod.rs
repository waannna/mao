//! Memory and personality system with SQLite persistence

use crate::utils::{Result, Error, paths};
use rusqlite::{Connection, params, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use parking_lot::Mutex;
use uuid::Uuid;
use chrono::{DateTime, Utc};

pub mod schema;
pub mod personality;
pub mod conversation;
pub mod fact;
pub mod preference;
pub mod mood;

pub use personality::Personality;
pub use conversation::Conversation;
pub use fact::Fact;
pub use preference::Preference;
pub use mood::MoodLog;

pub struct MemoryStore {
    conn: Arc<Mutex<Connection>>,
}

impl MemoryStore {
    pub fn new() -> Result<Self> {
        let data_dir = paths::get_data_dir();
        std::fs::create_dir_all(&data_dir)?;
        let db_path = data_dir.join("mao.db");
        
        let conn = Connection::open(&db_path)?;
        
        // Enable WAL mode for better concurrency
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        
        // Run migrations
        Self::migrate(&conn)?;
        
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    fn migrate(conn: &Connection) -> Result<()> {
        conn.execute_batch(include_str!("migrations/001_initial.sql"))?;
        Ok(())
    }

    pub fn get_connection(&self) -> Arc<Mutex<Connection>> {
        self.conn.clone()
    }
}

// Re-export schema functions
pub use schema::*;