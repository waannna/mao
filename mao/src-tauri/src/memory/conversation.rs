//! Conversation management

use crate::utils::{Result, Error};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use parking_lot::Mutex;
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Conversation {
    pub id: Option<i64>,
    pub uuid: String,
    pub personality_id: i64,
    pub provider_id: String,
    pub model_name: String,
    pub title: Option<String>,
    pub message_count: i32,
    pub total_tokens: i32,
    pub started_at: Option<String>,
    pub updated_at: Option<String>,
    pub ended_at: Option<String>,
    pub is_archived: bool,
}

impl Conversation {
    pub fn new(personality_id: i64, provider_id: &str, model_name: &str) -> Self {
        Self {
            id: None,
            uuid: Uuid::new_v4().to_string(),
            personality_id,
            provider_id: provider_id.to_string(),
            model_name: model_name.to_string(),
            title: None,
            message_count: 0,
            total_tokens: 0,
            started_at: None,
            updated_at: None,
            ended_at: None,
            is_archived: false,
        }
    }

    pub fn create(conn: &Arc<Mutex<rusqlite::Connection>>, mut conv: Self) -> Result<Self> {
        let conn_guard = conn.lock();
        let now = Utc::now().to_rfc3339();
        conv.started_at = Some(now.clone());
        conv.updated_at = Some(now.clone());

        conn_guard.execute(
            "INSERT INTO conversation (uuid, personality_id, provider_id, model_name, title,
             message_count, total_tokens, started_at, updated_at, is_archived)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                conv.uuid, conv.personality_id, conv.provider_id, conv.model_name,
                conv.title, conv.message_count, conv.total_tokens,
                conv.started_at, conv.updated_at, conv.is_archived
            ],
        )?;
        conv.id = Some(conn_guard.last_insert_rowid());
        Ok(conv)
    }

    pub fn get_by_uuid(conn: &Arc<Mutex<rusqlite::Connection>>, uuid: &str) -> Result<Option<Self>> {
        let conn_guard = conn.lock();
        let mut stmt = conn_guard.prepare(
            "SELECT id, uuid, personality_id, provider_id, model_name, title,
             message_count, total_tokens, started_at, updated_at, ended_at, is_archived
             FROM conversation WHERE uuid = ?1"
        )?;
        let result = stmt.query_row([uuid], |row| Ok(Self::from_row(row))).optional()?;
        Ok(result)
    }

    pub fn get_recent(conn: &Arc<Mutex<rusqlite::Connection>>, limit: usize, archived: bool) -> Result<Vec<Self>> {
        let conn_guard = conn.lock();
        let mut stmt = conn_guard.prepare(
            "SELECT id, uuid, personality_id, provider_id, model_name, title,
             message_count, total_tokens, started_at, updated_at, ended_at, is_archived
             FROM conversation WHERE is_archived = ?1 ORDER BY updated_at DESC LIMIT ?2"
        )?;
        let rows = stmt.query_map(params![archived as i32, limit as i32], |row| Ok(Self::from_row(row)))?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    pub fn update(&mut self, conn: &Arc<Mutex<rusqlite::Connection>>) -> Result<()> {
        let conn_guard = conn.lock();
        let now = Utc::now().to_rfc3339();
        self.updated_at = Some(now.clone());

        conn_guard.execute(
            "UPDATE conversation SET title = ?1, message_count = ?2, total_tokens = ?3,
             updated_at = ?4, ended_at = ?5, is_archived = ?6 WHERE id = ?7",
            params![
                self.title, self.message_count, self.total_tokens,
                self.updated_at, self.ended_at, self.is_archived, self.id
            ],
        )?;
        Ok(())
    }

    pub fn add_message(&mut self, conn: &Arc<Mutex<rusqlite::Connection>>, tokens: i32) -> Result<()> {
        self.message_count += 1;
        self.total_tokens += tokens;
        self.update(conn)
    }

    pub fn archive(&mut self, conn: &Arc<Mutex<rusqlite::Connection>>) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        self.is_archived = true;
        self.ended_at = Some(now.clone());
        self.update(conn)
    }

    fn from_row(row: &rusqlite::Row) -> Self {
        Self {
            id: row.get(0).ok(),
            uuid: row.get(1).unwrap_or_default(),
            personality_id: row.get(2).unwrap_or(0),
            provider_id: row.get(3).unwrap_or_default(),
            model_name: row.get(4).unwrap_or_default(),
            title: row.get(5).ok(),
            message_count: row.get(6).unwrap_or(0),
            total_tokens: row.get(7).unwrap_or(0),
            started_at: row.get(8).ok(),
            updated_at: row.get(9).ok(),
            ended_at: row.get(10).ok(),
            is_archived: row.get(11).unwrap_or(false),
        }
    }
}