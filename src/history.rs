use crate::config::Config;
use crate::models::HistoryEntry;
use rusqlite::{params, Connection};
use std::path::Path;
use std::sync::Mutex;

pub struct History {
    conn: Mutex<Connection>,
}

impl History {
    pub fn new(config: &Config) -> anyhow::Result<Self> {
        let db_path = shellexpand::full(&config.cache.db_path)?.into_owned();
        let db_path = Path::new(&db_path);

        // Ensure parent directory exists
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let conn = Connection::open(db_path)?;

        // Create history table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                query_text TEXT NOT NULL,
                chosen_command TEXT,
                mode TEXT NOT NULL,
                created_at INTEGER NOT NULL
            )",
            [],
        )?;

        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    /// Add a new history entry
    pub fn add(&self, query_text: &str, chosen_command: Option<&str>, mode: &str) -> anyhow::Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::ZERO)
            .as_secs() as i64;

        conn.execute(
            "INSERT INTO history (query_text, chosen_command, mode, created_at) VALUES (?, ?, ?, ?)",
            params![query_text, chosen_command, mode, now],
        )?;

        Ok(())
    }

    /// Get recent history entries
    pub fn recent(&self, limit: usize) -> anyhow::Result<Vec<HistoryEntry>> {
        let conn = self.conn.lock().unwrap();

        let mut stmt = conn.prepare(
            "SELECT id, query_text, chosen_command, mode, created_at 
             FROM history ORDER BY created_at DESC LIMIT ?"
        )?;

        let rows = stmt.query_map(params![limit as i64], |row| {
            Ok(HistoryEntry {
                id: row.get(0)?,
                query_text: row.get(1)?,
                chosen_command: row.get(2)?,
                mode: row.get(3)?,
                created_at: row.get::<_, i64>(4)?.to_string(),
            })
        })?;

        let mut entries = Vec::new();
        for row in rows {
            entries.push(row?);
        }

        Ok(entries)
    }
}

use std::time::{SystemTime, UNIX_EPOCH, Duration};
