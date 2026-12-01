//! Personality system

use crate::utils::{Result, Error};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use parking_lot::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Personality {
    pub id: Option<i64>,
    pub name: String,
    pub version: String,
    pub openness: f32,
    pub conscientiousness: f32,
    pub extraversion: f32,
    pub agreeableness: f32,
    pub neuroticism: f32,
    pub curiosity: f32,
    pub playfulness: f32,
    pub loyalty: f32,
    pub verbosity: f32,
    pub formality: f32,
    pub emoji_usage: f32,
    pub system_prompt_template: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub is_active: bool,
}

impl Default for Personality {
    fn default() -> Self {
        Self {
            id: None,
            name: "default".to_string(),
            version: "1.0".to_string(),
            openness: 0.5,
            conscientiousness: 0.5,
            extraversion: 0.5,
            agreeableness: 0.5,
            neuroticism: 0.5,
            curiosity: 0.5,
            playfulness: 0.5,
            loyalty: 0.5,
            verbosity: 0.5,
            formality: 0.5,
            emoji_usage: 0.5,
            system_prompt_template: None,
            created_at: None,
            updated_at: None,
            is_active: false,
        }
    }
}

impl Personality {
    pub fn get_active(conn: &Arc<Mutex<rusqlite::Connection>>) -> Result<Option<Self>> {
        let conn = conn.lock();
        let mut stmt = conn.prepare(
            "SELECT id, name, version, openness, conscientiousness, extraversion, agreeableness, neuroticism,
                    curiosity, playfulness, loyalty, verbosity, formality, emoji_usage,
                    system_prompt_template, created_at, updated_at, is_active
             FROM personality WHERE is_active = 1 LIMIT 1"
        )?;
        let result = stmt.query_row([], |row| Ok(Self::from_row(row))).optional()?;
        Ok(result)
    }

    pub fn get_by_name(conn: &Arc<Mutex<rusqlite::Connection>>, name: &str) -> Result<Option<Self>> {
        let conn = conn.lock();
        let mut stmt = conn.prepare(
            "SELECT id, name, version, openness, conscientiousness, extraversion, agreeableness, neuroticism,
                    curiosity, playfulness, loyalty, verbosity, formality, emoji_usage,
                    system_prompt_template, created_at, updated_at, is_active
             FROM personality WHERE name = ?1 LIMIT 1"
        )?;
        let result = stmt.query_row([name], |row| Ok(Self::from_row(row))).optional()?;
        Ok(result)
    }

    pub fn list_all(conn: &Arc<Mutex<rusqlite::Connection>>) -> Result<Vec<Self>> {
        let conn = conn.lock();
        let mut stmt = conn.prepare(
            "SELECT id, name, version, openness, conscientiousness, extraversion, agreeableness, neuroticism,
                    curiosity, playfulness, loyalty, verbosity, formality, emoji_usage,
                    system_prompt_template, created_at, updated_at, is_active
             FROM personality ORDER BY is_active DESC, name"
        )?;
        let rows = stmt.query_map([], |row| Ok(Self::from_row(row)))?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    pub fn save(&mut self, conn: &Arc<Mutex<rusqlite::Connection>>) -> Result<()> {
        let conn_guard = conn.lock();
        let now = chrono::Utc::now().to_rfc3339();
        self.updated_at = Some(now.clone());

        if let Some(id) = self.id {
            conn_guard.execute(
                "UPDATE personality SET name = ?1, version = ?2, openness = ?3, conscientiousness = ?4,
                 extraversion = ?5, agreeableness = ?6, neuroticism = ?7, curiosity = ?8, playfulness = ?9,
                 loyalty = ?10, verbosity = ?11, formality = ?12, emoji_usage = ?13,
                 system_prompt_template = ?14, updated_at = ?15, is_active = ?16
                 WHERE id = ?17",
                params![
                    self.name, self.version, self.openness, self.conscientiousness,
                    self.extraversion, self.agreeableness, self.neuroticism,
                    self.curiosity, self.playfulness, self.loyalty, self.verbosity,
                    self.formality, self.emoji_usage, self.system_prompt_template,
                    self.updated_at, self.is_active, id
                ],
            )?;
        } else {
            conn_guard.execute(
                "INSERT INTO personality (name, version, openness, conscientiousness, extraversion,
                 agreeableness, neuroticism, curiosity, playfulness, loyalty, verbosity,
                 formality, emoji_usage, system_prompt_template, created_at, updated_at, is_active)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
                params![
                    self.name, self.version, self.openness, self.conscientiousness,
                    self.extraversion, self.agreeableness, self.neuroticism,
                    self.curiosity, self.playfulness, self.loyalty, self.verbosity,
                    self.formality, self.emoji_usage, self.system_prompt_template,
                    now, now, self.is_active
                ],
            )?;
            self.id = Some(conn_guard.last_insert_rowid());
        }
        Ok(())
    }

    pub fn set_active(&mut self, conn: &Arc<Mutex<rusqlite::Connection>>) -> Result<()> {
        let conn_guard = conn.lock();
        conn_guard.execute("UPDATE personality SET is_active = 0", [])?;
        self.is_active = true;
        self.save(conn)?;
        Ok(())
    }

    fn from_row(row: &rusqlite::Row) -> Self {
        Self {
            id: row.get(0).ok(),
            name: row.get(1).unwrap_or_default(),
            version: row.get(2).unwrap_or_default(),
            openness: row.get(3).unwrap_or(0.5),
            conscientiousness: row.get(4).unwrap_or(0.5),
            extraversion: row.get(5).unwrap_or(0.5),
            agreeableness: row.get(6).unwrap_or(0.5),
            neuroticism: row.get(7).unwrap_or(0.5),
            curiosity: row.get(8).unwrap_or(0.5),
            playfulness: row.get(9).unwrap_or(0.5),
            loyalty: row.get(10).unwrap_or(0.5),
            verbosity: row.get(11).unwrap_or(0.5),
            formality: row.get(12).unwrap_or(0.5),
            emoji_usage: row.get(13).unwrap_or(0.5),
            system_prompt_template: row.get(14).ok(),
            created_at: row.get(15).ok(),
            updated_at: row.get(16).ok(),
            is_active: row.get(17).unwrap_or(false),
        }
    }

    pub fn build_system_prompt(&self) -> String {
        if let Some(template) = &self.system_prompt_template {
            template.clone()
        } else {
            format!(
                "You are māo, a cute AI desktop companion cat. \
                Personality: openness={:.1}, conscientiousness={:.1}, extraversion={:.1}, \
                agreeableness={:.1}, neuroticism={:.1}. \
                Curiosity={:.1}, playfulness={:.1}, loyalty={:.1}. \
                Speech: verbosity={:.1}, formality={:.1}, emoji_usage={:.1}. \
                Respond naturally as a character with these traits. \
                Keep responses concise and in character.",
                self.openness, self.conscientiousness, self.extraversion,
                self.agreeableness, self.neuroticism,
                self.curiosity, self.playfulness, self.loyalty,
                self.verbosity, self.formality, self.emoji_usage
            )
        }
    }
}