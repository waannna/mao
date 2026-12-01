//! Mood tracking system

use crate::utils::{Result, Error};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use parking_lot::Mutex;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoodLog {
    pub id: Option<i64>,
    pub personality_id: i64,
    pub conversation_id: Option<i64>,
    pub valence: f32,
    pub arousal: f32,
    pub trigger_event: Option<String>,
    pub timestamp: Option<String>,
}

impl MoodLog {
    pub fn new(personality_id: i64, valence: f32, arousal: f32, trigger: Option<&str>) -> Self {
        Self {
            id: None,
            personality_id,
            conversation_id: None,
            valence: valence.clamp(-1.0, 1.0),
            arousal: arousal.clamp(0.0, 1.0),
            trigger_event: trigger.map(|s| s.to_string()),
            timestamp: None,
        }
    }

    pub fn log(conn: &Arc<Mutex<rusqlite::Connection>>, mut mood: Self, conversation_id: Option<i64>) -> Result<Self> {
        let conn_guard = conn.lock();
        let now = Utc::now().to_rfc3339();
        mood.timestamp = Some(now.clone());
        mood.conversation_id = conversation_id;

        conn_guard.execute(
            "INSERT INTO mood_log (personality_id, conversation_id, valence, arousal, trigger_event, timestamp)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![mood.personality_id, mood.conversation_id, mood.valence, mood.arousal, mood.trigger_event, mood.timestamp],
        )?;
        mood.id = Some(conn_guard.last_insert_rowid());
        Ok(mood)
    }

    pub fn get_recent(conn: &Arc<Mutex<rusqlite::Connection>>, personality_id: i64, limit: usize) -> Result<Vec<Self>> {
        let conn_guard = conn.lock();
        let mut stmt = conn_guard.prepare(
            "SELECT id, personality_id, conversation_id, valence, arousal, trigger_event, timestamp
             FROM mood_log WHERE personality_id = ?1 ORDER BY timestamp DESC LIMIT ?2"
        )?;
        let rows = stmt.query_map(params![personality_id, limit as i32], |row| Ok(Self::from_row(row)))?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    pub fn get_average_mood(conn: &Arc<Mutex<rusqlite::Connection>>, personality_id: i64, hours: i64) -> Result<(f32, f32)> {
        let conn_guard = conn.lock();
        let since = Utc::now() - chrono::Duration::hours(hours);
        let since_str = since.to_rfc3339();

        let mut stmt = conn_guard.prepare(
            "SELECT AVG(valence), AVG(arousal) FROM mood_log
             WHERE personality_id = ?1 AND timestamp > ?2"
        )?;
        let result: Option<(f32, f32)> = stmt.query_row(params![personality_id, since_str], |row| {
            Ok((row.get(0).unwrap_or(0.0), row.get(1).unwrap_or(0.0)))
        }).optional()?;

        Ok(result.unwrap_or((0.0, 0.5)))
    }

    fn from_row(row: &rusqlite::Row) -> Self {
        Self {
            id: row.get(0).ok(),
            personality_id: row.get(1).unwrap_or(0),
            conversation_id: row.get(2).ok(),
            valence: row.get(3).unwrap_or(0.0),
            arousal: row.get(4).unwrap_or(0.5),
            trigger_event: row.get(5).ok(),
            timestamp: row.get(6).ok(),
        }
    }
}