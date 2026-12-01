//! Fact extraction and semantic memory

use crate::utils::{Result, Error};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use parking_lot::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Fact {
    pub id: Option<i64>,
    pub subject: String,
    pub predicate: String,
    pub object: String,
    pub confidence: f32,
    pub source_conversation_id: Option<i64>,
    pub access_count: i32,
    pub learned_at: Option<String>,
    pub last_accessed: Option<String>,
    pub is_verified: bool,
}

impl Fact {
    pub fn new(subject: &str, predicate: &str, object: &str, confidence: f32) -> Self {
        Self {
            id: None,
            subject: subject.to_string(),
            predicate: predicate.to_string(),
            object: object.to_string(),
            confidence,
            source_conversation_id: None,
            access_count: 0,
            learned_at: None,
            last_accessed: None,
            is_verified: false,
        }
    }

    pub fn create(conn: &Arc<Mutex<rusqlite::Connection>>, mut fact: Self, conversation_id: Option<i64>) -> Result<Self> {
        let conn_guard = conn.lock();
        let now = chrono::Utc::now().to_rfc3339();
        fact.learned_at = Some(now.clone());
        fact.source_conversation_id = conversation_id;

        conn_guard.execute(
            "INSERT OR IGNORE INTO fact (subject, predicate, object, confidence, source_conversation_id,
             learned_at, access_count, is_verified)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                fact.subject, fact.predicate, fact.object, fact.confidence,
                fact.source_conversation_id, fact.learned_at, fact.access_count, fact.is_verified
            ],
        )?;
        fact.id = Some(conn_guard.last_insert_rowid());
        Ok(fact)
    }

    pub fn get_by_id(conn: &Arc<Mutex<rusqlite::Connection>>, id: i64) -> Result<Option<Self>> {
        let conn_guard = conn.lock();
        let mut stmt = conn_guard.prepare(
            "SELECT id, subject, predicate, object, confidence, source_conversation_id,
             access_count, learned_at, last_accessed, is_verified FROM fact WHERE id = ?1"
        )?;
        let result = stmt.query_row([id], |row| Ok(Self::from_row(row))).optional()?;
        Ok(result)
    }

    pub fn find_by_subject(conn: &Arc<Mutex<rusqlite::Connection>>, subject: &str, limit: usize) -> Result<Vec<Self>> {
        let conn_guard = conn.lock();
        let mut stmt = conn_guard.prepare(
            "SELECT id, subject, predicate, object, confidence, source_conversation_id,
             access_count, learned_at, last_accessed, is_verified
             FROM fact WHERE subject = ?1 ORDER BY confidence DESC LIMIT ?2"
        )?;
        let rows = stmt.query_map(params![subject, limit as i32], |row| Ok(Self::from_row(row)))?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    pub fn find_by_subject_predicate(conn: &Arc<Mutex<rusqlite::Connection>>, subject: &str, predicate: &str) -> Result<Vec<Self>> {
        let conn_guard = conn.lock();
        let mut stmt = conn_guard.prepare(
            "SELECT id, subject, predicate, object, confidence, source_conversation_id,
             access_count, learned_at, last_accessed, is_verified
             FROM fact WHERE subject = ?1 AND predicate = ?2 ORDER BY confidence DESC"
        )?;
        let rows = stmt.query_map(params![subject, predicate], |row| Ok(Self::from_row(row)))?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    pub fn search(conn: &Arc<Mutex<rusqlite::Connection>>, query: &str, limit: usize) -> Result<Vec<Self>> {
        let conn_guard = conn.lock();
        let search_term = format!("%{}%", query);
        let mut stmt = conn_guard.prepare(
            "SELECT id, subject, predicate, object, confidence, source_conversation_id,
             access_count, learned_at, last_accessed, is_verified
             FROM fact WHERE subject LIKE ?1 OR predicate LIKE ?1 OR object LIKE ?1
             ORDER BY confidence DESC LIMIT ?2"
        )?;
        let rows = stmt.query_map(params![search_term, limit as i32], |row| Ok(Self::from_row(row)))?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    pub fn increment_access(&mut self, conn: &Arc<Mutex<rusqlite::Connection>>) -> Result<()> {
        let conn_guard = conn.lock();
        let now = chrono::Utc::now().to_rfc3339();
        self.access_count += 1;
        self.last_accessed = Some(now.clone());

        conn_guard.execute(
            "UPDATE fact SET access_count = ?1, last_accessed = ?2 WHERE id = ?3",
            params![self.access_count, self.last_accessed, self.id],
        )?;
        Ok(())
    }

    pub fn update_confidence(&mut self, conn: &Arc<Mutex<rusqlite::Connection>>, new_confidence: f32) -> Result<()> {
        let conn_guard = conn.lock();
        self.confidence = new_confidence;
        conn_guard.execute(
            "UPDATE fact SET confidence = ?1 WHERE id = ?2",
            params![self.confidence, self.id],
        )?;
        Ok(())
    }

    fn from_row(row: &rusqlite::Row) -> Self {
        Self {
            id: row.get(0).ok(),
            subject: row.get(1).unwrap_or_default(),
            predicate: row.get(2).unwrap_or_default(),
            object: row.get(3).unwrap_or_default(),
            confidence: row.get(4).unwrap_or(0.5),
            source_conversation_id: row.get(5).ok(),
            access_count: row.get(6).unwrap_or(0),
            learned_at: row.get(7).ok(),
            last_accessed: row.get(8).ok(),
            is_verified: row.get(9).unwrap_or(false),
        }
    }
}