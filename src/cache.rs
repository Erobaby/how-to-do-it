use crate::config::Config;
use crate::models::CacheEntry;
use rusqlite::{params, Connection};
use std::path::Path;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH, Duration};

pub struct Cache {
    conn: Mutex<Connection>,
    ttl_hours: u64,
}

impl Cache {
    pub fn new(config: &Config) -> anyhow::Result<Self> {
        let db_path = shellexpand::full(&config.cache.db_path)?.into_owned();
        let db_path = Path::new(&db_path);

        // Ensure parent directory exists
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let conn = Connection::open(db_path)?;

        // Create tables if not exist
        conn.execute(
            "CREATE TABLE IF NOT EXISTS cache (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                query_hash TEXT NOT NULL UNIQUE,
                query_text TEXT NOT NULL,
                command TEXT NOT NULL,
                explanation TEXT NOT NULL,
                created_at INTEGER NOT NULL
            )",
            [],
        )?;

        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_cache_query_hash ON cache(query_hash)",
            [],
        )?;

        Ok(Self {
            conn: Mutex::new(conn),
            ttl_hours: config.cache.ttl_hours,
        })
    }

    /// Get cached entry by query hash
    pub fn get(&self, query_hash: &str) -> anyhow::Result<Option<CacheEntry>> {
        let conn = self.conn.lock().unwrap();

        // Clean expired entries first
        let cutoff = now_minus_hours(self.ttl_hours);
        conn.execute(
            "DELETE FROM cache WHERE created_at < ?",
            params![cutoff],
        )?;

        let mut stmt = conn.prepare(
            "SELECT id, query_hash, query_text, command, explanation, created_at 
             FROM cache WHERE query_hash = ?"
        )?;

        let mut rows = stmt.query(params![query_hash])?;

        if let Some(row) = rows.next()? {
            Ok(Some(CacheEntry {
                id: row.get(0)?,
                query_hash: row.get(1)?,
                query_text: row.get(2)?,
                command: row.get(3)?,
                explanation: row.get(4)?,
                created_at: row.get::<_, i64>(5)?.to_string(),
            }))
        } else {
            Ok(None)
        }
    }

    /// Insert a new cache entry
    pub fn insert(&self, query_hash: &str, query_text: &str, command: &str, explanation: &str) -> anyhow::Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = now_as_unix();

        conn.execute(
            "INSERT OR REPLACE INTO cache (query_hash, query_text, command, explanation, created_at) 
             VALUES (?, ?, ?, ?, ?)",
            params![query_hash, query_text, command, explanation, now],
        )?;

        Ok(())
    }
}

fn now_as_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_secs() as i64
}

fn now_minus_hours(hours: u64) -> i64 {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO);
    let cutoff = now - Duration::from_secs(hours * 3600);
    cutoff.as_secs() as i64
}
