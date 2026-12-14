use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Error returned by the SQLite repository layer.
#[derive(Debug, Error)]
pub enum StoreError {
    #[error("sqlite error: {0}")]
    Sql(#[from] rusqlite::Error),

    #[error("task join error: {0}")]
    Join(#[from] tokio::task::JoinError),

    #[error("lock poisoned")]
    LockPoisoned,
}

/// Input payload to insert a new record into SQLite.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewRecord {
    pub url: String,
    pub title: String,
}

/// Persisted database row.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecordRow {
    pub id: i64,
    pub url: String,
    pub title: String,
    pub created_at: DateTime<Utc>,
}

/// Thread-safe SQLite wrapper supporting synchronous and `spawn_blocking` async access.
#[derive(Clone)]
pub struct SqliteStore {
    conn: Arc<Mutex<Connection>>,
}

impl SqliteStore {
    /// Opens an isolated in-memory SQLite database (great for tests).
    pub fn open_in_memory() -> Result<Self, StoreError> {
        todo!("Day 24: implement SqliteStore::open_in_memory")
    }

    /// Creates the `records` table if it does not exist yet.
    pub fn init_schema(&self) -> Result<(), StoreError> {
        let _ = &self.conn;
        todo!("Day 24: implement SqliteStore::init_schema")
    }

    /// Inserts a new record using parameterized SQL and returns the stored `RecordRow`.
    pub fn insert_record(&self, _new: &NewRecord) -> Result<RecordRow, StoreError> {
        todo!("Day 24: implement SqliteStore::insert_record")
    }

    /// Async wrapper executing `insert_record` inside `tokio::task::spawn_blocking`.
    pub async fn insert_record_async(&self, _new: NewRecord) -> Result<RecordRow, StoreError> {
        let _ = anyhow::anyhow!("hint");
        todo!("Day 24: implement SqliteStore::insert_record_async via spawn_blocking")
    }

    /// Fetches a single record by primary key ID.
    pub fn get_record(&self, _id: i64) -> Result<Option<RecordRow>, StoreError> {
        todo!("Day 24: implement SqliteStore::get_record")
    }

    /// Lists all records ordered by `id ASC`.
    pub fn list_records(&self) -> Result<Vec<RecordRow>, StoreError> {
        todo!("Day 24: implement SqliteStore::list_records")
    }

    /// Searches records whose title or url contains `keyword` (case-insensitive `LIKE`).
    pub fn search_records(&self, _keyword: &str) -> Result<Vec<RecordRow>, StoreError> {
        todo!("Day 24: implement SqliteStore::search_records")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_day_24_ready() {
        assert_eq!(env!("CARGO_PKG_NAME"), "day-24");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 24"]
    fn test_sqlite_crud_and_search() {
        let store = SqliteStore::open_in_memory().unwrap();
        store.init_schema().unwrap();

        let r1 = store
            .insert_record(&NewRecord {
                url: String::from("https://rust-lang.org"),
                title: String::from("Rust Programming Language"),
            })
            .unwrap();
        let _r2 = store
            .insert_record(&NewRecord {
                url: String::from("https://tokio.rs"),
                title: String::from("Tokio Runtime"),
            })
            .unwrap();

        assert_eq!(
            store.get_record(r1.id).unwrap().unwrap().title,
            "Rust Programming Language"
        );
        assert_eq!(store.list_records().unwrap().len(), 2);
        assert_eq!(store.search_records("tokio").unwrap().len(), 1);
    }

    #[tokio::test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 24"]
    async fn test_insert_record_async_spawn_blocking() {
        let store = SqliteStore::open_in_memory().unwrap();
        store.init_schema().unwrap();

        let row = store
            .insert_record_async(NewRecord {
                url: String::from("https://docs.rs/axum"),
                title: String::from("Axum Docs"),
            })
            .await
            .unwrap();
        assert_eq!(row.title, "Axum Docs");
    }
}
