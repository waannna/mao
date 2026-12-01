//! Database schema and migrations

pub const MIGRATION_001: &str = include_str!("migrations/001_initial.sql");

pub fn run_migrations(conn: &rusqlite::Connection) -> crate::utils::Result<()> {
    conn.execute_batch(MIGRATION_001)?;
    Ok(())
}