//! Preference learning system

use crate::utils::{Result, Error};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use parking_lot::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Preference {
    pub id: Option<i64>,
    pub category: String,
    pub key: String,
    pub value_json: String,
    pub strength: f32,
    pub source_conversation_id: Option<i64>,
    pub fact_id: Option<i64>,
    pub learned_at: Option<String>,
    pub updated_at: Option<String>,
}

impl Preference {
    pub fn new(category: &str, key: &str, value: &serde_json::Value, strength: f32) -> Self {
        Self {
            id: None,
            category: category.to_string(),
            key: key.to_string(),
            value_json: value.to_string(),
            strength,
            source_conversation_id: None,
            fact_id: None,
            learned_at: None,
            updated_at: None,
        }
    }

    pub fn get(conn: &Arc<Mutex<rusqlite::Connection>>, category: &str, key: &str) -> Result<Option<Self>> {
        let conn_guard = conn.lock();
        let mut stmt = conn_guard.prepare(
            "SELECT id, category, key, value_json, strength, source_conversation_id,
             fact_id, learned_at, updated_at FROM preference WHERE category = ?1 AND key = ?2"
        )?;
        let result = stmt.query_row(params![category, key], |row| Ok(Self::from_row(row))).optional()?;
        Ok(result)
    }

    pub fn get_category(conn: &Arc<Mutex<rusqlite::Connection>>, category: &str) -> Result<Vec<Self>> {
        let conn_guard = conn.lock();
        let mut stmt = conn_guard.prepare(
            "SELECT id, category, key, value_json, strength, source_conversation_id,
             fact_id, learned_at, updated_at FROM preference WHERE category = ?1 ORDER BY strength DESC"
        )?;
        let rows = stmt.query_map([category], |row| Ok(Self::from_row(row)))?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    pub fn set(conn: &Arc<Mutex<rusqlite::Connection>>, mut pref: Self, conversation_id: Option<i64>, fact_id: Option<i64>) -> Result<Self> {
        let conn_guard = conn.lock();
        let now = chrono::Utc::now().to_rfc3339();

        if let Some(existing) = Self::get(conn, &pref.category, &pref.key)? {
            pref.id = existing.id;
            pref.strength = (pref.strength + existing.strength) / 2.0;
            pref.updated_at = Some(now.clone());

            conn_guard.execute(
                "UPDATE preference SET value_json = ?1, strength = ?2, source_conversation_id = ?3,
                 fact_id = ?4, updated_at = ?5 WHERE id = ?6",
                params![pref.value_json, pref.strength, conversation_id, fact_id, pref.updated_at, pref.id],
            )?;
        } else {
            pref.learned_at = Some(now.clone());
            pref.updated_at = Some(now.clone());
            pref.source_conversation_id = conversation_id;
            pref.fact_id = fact_id;

            conn_guard.execute(
                "INSERT INTO preference (category, key, value_json, strength, source_conversation_id,
                 fact_id, learned_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    pref.category, pref.key, pref.value_json, pref.strength,
                    pref.source_conversation_id, pref.fact_id, pref.learned_at, pref.updated_at
                ],
            )?;
            pref.id = Some(conn_guard.last_insert_rowid());
        }
        Ok(pref)
    }

    pub fn delete(conn: &Arc<Mutex<rusqlite::Connection>>, category: &str, key: &str) -> Result<()> {
        let conn_guard = conn.lock();
        conn_guard.execute("DELETE FROM preference WHERE category = ?1 AND key = ?2", params![category, key])?;
        Ok(())
    }

    pub fn get_value<T: for<'de> Deserialize<'de>>(&self) -> Result<T> {
        Ok(serde_json::from_str(&self.value_json)?)
    }

    fn from_row(row: &rusqlite::Row) -> Self {
        Self {
            id: row.get(0).ok(),
            category: row.get(1).unwrap_or_default(),
            key: row.get(2).unwrap_or_default(),
            value_json: row.get(3).unwrap_or_default(),
            strength: row.get(4).unwrap_or(0.5),
            source_conversation_id: row.get(5).ok(),
            fact_id: row.get(6).ok(),
            learned_at: row.get(7).ok(),
            updated_at: row.get(8).ok(),
        }
    }
}