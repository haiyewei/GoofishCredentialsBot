use std::sync::{Arc, Mutex};

use gcbot_core::error::{AppError, AppResult};
use rusqlite::Connection;

#[derive(Clone)]
pub struct Db {
    conn: Arc<Mutex<Connection>>,
}

pub fn db_err(e: rusqlite::Error) -> AppError {
    AppError::Internal(format!("database error: {e}"))
}

impl Db {
    pub fn open(path: &str) -> AppResult<Self> {
        if path != ":memory:" {
            if let Some(parent) = std::path::Path::new(path).parent() {
                if !parent.as_os_str().is_empty() {
                    std::fs::create_dir_all(parent)
                        .map_err(|e| AppError::Internal(format!("create db dir failed: {e}")))?;
                }
            }
        }
        let conn = Connection::open(path).map_err(db_err)?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000; PRAGMA synchronous = NORMAL;",
        )
        .map_err(db_err)?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        crate::migrate::run_migrations(&db)?;
        Ok(db)
    }

    pub fn with_conn<T>(&self, f: impl FnOnce(&mut Connection) -> AppResult<T>) -> AppResult<T> {
        let mut guard = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("database lock poisoned".into()))?;
        f(&mut guard)
    }
}
