use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::Connection;

use crate::error::AppError;
use crate::models::{RecordQuery, ScrapedRecord};

/// Thread-safe SQLite repository wrapping `rusqlite::Connection`.
#[derive(Clone)]
pub struct SqliteRepository {
    conn: Arc<Mutex<Connection>>,
}

impl SqliteRepository {
    /// Opens (or creates) a file-backed SQLite database at `path`.
    pub fn open_file(path: impl AsRef<Path>) -> Result<Self, AppError> {
        let conn = Connection::open(path)?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    /// Opens an isolated in-memory SQLite database for deterministic tests.
    pub fn open_in_memory() -> Result<Self, AppError> {
        let conn = Connection::open_in_memory()?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    /// Initializes the `scraped_records` schema and indexes if absent.
    pub fn init_schema(&self) -> Result<(), AppError> {
        let _ = &self.conn;
        todo!("Day 28: implement SqliteRepository::init_schema")
    }

    /// Persists a slice of `ScrapedRecord` values inside a transaction and returns row count saved.
    pub fn save_records(&self, _records: &[ScrapedRecord]) -> Result<usize, AppError> {
        todo!("Day 28: implement SqliteRepository::save_records")
    }

    /// Lists stored records matching optional `q` keyword and `limit`.
    pub fn list_records(&self, _query: &RecordQuery) -> Result<Vec<ScrapedRecord>, AppError> {
        todo!("Day 28: implement SqliteRepository::list_records")
    }

    /// Fetches a single record by primary key ID.
    pub fn get_record_by_id(&self, _id: i64) -> Result<Option<ScrapedRecord>, AppError> {
        todo!("Day 28: implement SqliteRepository::get_record_by_id")
    }

    /// Counts total persisted records.
    pub fn count_records(&self) -> Result<usize, AppError> {
        todo!("Day 28: implement SqliteRepository::count_records")
    }
}
