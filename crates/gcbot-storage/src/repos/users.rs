use std::collections::HashMap;

use gcbot_core::error::{AppError, AppResult};
use gcbot_core::models::{SessionInfo, User};
use rusqlite::{params, Row};

use crate::pool::{db_err, Db};

fn row_to_user(row: &Row<'_>) -> rusqlite::Result<User> {
    Ok(User {
        id: row.get(0)?,
        username: row.get(1)?,
        password_hash: row.get(2)?,
        display_name: row.get(3)?,
        role: row.get(4)?,
        disabled: row.get::<_, i64>(5)? != 0,
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
    })
}

const USER_COLS: &str =
    "id, username, password_hash, display_name, role, disabled, created_at, updated_at";

pub fn count_users(db: &Db) -> AppResult<i64> {
    db.with_conn(|conn| {
        conn.query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0))
            .map_err(db_err)
    })
}

pub fn create_user(
    db: &Db,
    username: &str,
    password_hash: &str,
    display_name: Option<&str>,
    role: &str,
    now: i64,
) -> AppResult<User> {
    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO users(username, password_hash, display_name, role, disabled, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, 0, ?5, ?5)",
            params![username, password_hash, display_name, role, now],
        )
        .map_err(db_err)?;
        let id = conn.last_insert_rowid();
        let sql = format!("SELECT {USER_COLS} FROM users WHERE id = ?1");
        conn.query_row(&sql, params![id], row_to_user).map_err(db_err)
    })
}

/// 原子创建首个管理员：仅当 users 表为空时成功，避免并发初始化竞态。
pub fn create_first_user(
    db: &Db,
    username: &str,
    password_hash: &str,
    display_name: Option<&str>,
    role: &str,
    now: i64,
) -> AppResult<Option<User>> {
    db.with_conn(|conn| {
        let tx = conn.transaction().map_err(db_err)?;
        let count: i64 = tx
            .query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0))
            .map_err(db_err)?;
        if count > 0 {
            return Ok(None);
        }
        tx.execute(
            "INSERT INTO users(username, password_hash, display_name, role, disabled, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, 0, ?5, ?5)",
            params![username, password_hash, display_name, role, now],
        )
        .map_err(db_err)?;
        let id = tx.last_insert_rowid();
        let sql = format!("SELECT {USER_COLS} FROM users WHERE id = ?1");
        let user = tx.query_row(&sql, params![id], row_to_user).map_err(db_err)?;
        tx.commit().map_err(db_err)?;
        Ok(Some(user))
    })
}

pub fn find_user_by_username(db: &Db, username: &str) -> AppResult<Option<User>> {
    db.with_conn(|conn| {
        let sql = format!("SELECT {USER_COLS} FROM users WHERE username = ?1");
        match conn.query_row(&sql, params![username], row_to_user) {
            Ok(u) => Ok(Some(u)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(db_err(e)),
        }
    })
}

pub fn find_user_by_id(db: &Db, id: i64) -> AppResult<Option<User>> {
    db.with_conn(|conn| {
        let sql = format!("SELECT {USER_COLS} FROM users WHERE id = ?1");
        match conn.query_row(&sql, params![id], row_to_user) {
            Ok(u) => Ok(Some(u)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(db_err(e)),
        }
    })
}

pub fn create_session(
    db: &Db,
    id_hash: &str,
    user_id: i64,
    expires_at: i64,
    user_agent: Option<&str>,
    ip: Option<&str>,
    now: i64,
) -> AppResult<()> {
    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO sessions(id, user_id, expires_at, created_at, last_seen_at, user_agent, ip)
             VALUES (?1, ?2, ?3, ?4, ?4, ?5, ?6)",
            params![id_hash, user_id, expires_at, now, user_agent, ip],
        )
        .map_err(db_err)?;
        Ok(())
    })
}

pub fn get_session(db: &Db, id_hash: &str) -> AppResult<Option<SessionInfo>> {
    db.with_conn(|conn| {
        match conn.query_row(
            "SELECT user_id, expires_at FROM sessions WHERE id = ?1",
            params![id_hash],
            |r| {
                Ok(SessionInfo {
                    user_id: r.get(0)?,
                    expires_at: r.get(1)?,
                })
            },
        ) {
            Ok(s) => Ok(Some(s)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(db_err(e)),
        }
    })
}

pub fn delete_session(db: &Db, id_hash: &str) -> AppResult<()> {
    db.with_conn(|conn| {
        conn.execute("DELETE FROM sessions WHERE id = ?1", params![id_hash])
            .map_err(db_err)?;
        Ok(())
    })
}

pub fn delete_expired_sessions(db: &Db, now: i64) -> AppResult<usize> {
    db.with_conn(|conn| {
        conn.execute("DELETE FROM sessions WHERE expires_at < ?1", params![now])
            .map_err(db_err)
    })
}

pub fn touch_session(db: &Db, id_hash: &str, now: i64) -> AppResult<()> {
    db.with_conn(|conn| {
        conn.execute(
            "UPDATE sessions SET last_seen_at = ?1 WHERE id = ?2",
            params![now, id_hash],
        )
        .map_err(db_err)?;
        Ok(())
    })
}

// -------------------- settings --------------------

pub fn get_setting(db: &Db, key: &str) -> AppResult<Option<String>> {
    db.with_conn(|conn| {
        match conn.query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![key],
            |r| r.get::<_, String>(0),
        ) {
            Ok(v) => Ok(Some(v)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(db_err(e)),
        }
    })
}

pub fn get_all_settings(db: &Db) -> AppResult<HashMap<String, String>> {
    db.with_conn(|conn| {
        let mut stmt = conn
            .prepare("SELECT key, value FROM settings")
            .map_err(db_err)?;
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .map_err(db_err)?;
        let mut map = HashMap::new();
        for row in rows {
            let (k, v) = row.map_err(db_err)?;
            map.insert(k, v);
        }
        Ok(map)
    })
}

pub fn set_setting(
    db: &Db,
    key: &str,
    value: &str,
    updated_by: Option<i64>,
    now: i64,
) -> AppResult<()> {
    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO settings(key, value, is_secret, updated_by, updated_at)
             VALUES (?1, ?2, 0, ?3, ?4)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_by = excluded.updated_by, updated_at = excluded.updated_at",
            params![key, value, updated_by, now],
        )
        .map_err(db_err)?;
        Ok(())
    })
}

// -------------------- secrets --------------------

pub fn set_secret(
    db: &Db,
    name: &str,
    ciphertext: &[u8],
    nonce: &[u8],
    key_version: i64,
    updated_by: Option<i64>,
    now: i64,
) -> AppResult<()> {
    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO secrets(name, ciphertext, nonce, key_version, updated_by, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(name) DO UPDATE SET ciphertext = excluded.ciphertext, nonce = excluded.nonce,
               key_version = excluded.key_version, updated_by = excluded.updated_by, updated_at = excluded.updated_at",
            params![name, ciphertext, nonce, key_version, updated_by, now],
        )
        .map_err(db_err)?;
        Ok(())
    })
}

pub fn get_secret(db: &Db, name: &str) -> AppResult<Option<(Vec<u8>, Vec<u8>, i64)>> {
    db.with_conn(|conn| {
        match conn.query_row(
            "SELECT ciphertext, nonce, key_version FROM secrets WHERE name = ?1",
            params![name],
            |r| {
                Ok((
                    r.get::<_, Vec<u8>>(0)?,
                    r.get::<_, Vec<u8>>(1)?,
                    r.get::<_, i64>(2)?,
                ))
            },
        ) {
            Ok(v) => Ok(Some(v)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(db_err(e)),
        }
    })
}

pub fn delete_secret(db: &Db, name: &str) -> AppResult<()> {
    db.with_conn(|conn| {
        conn.execute("DELETE FROM secrets WHERE name = ?1", params![name])
            .map_err(db_err)?;
        Ok(())
    })
}

// -------------------- audit --------------------

pub fn add_audit(
    db: &Db,
    user_id: Option<i64>,
    action: &str,
    resource_type: Option<&str>,
    resource_id: Option<&str>,
    detail_json: Option<&str>,
    ip: Option<&str>,
    now: i64,
) -> AppResult<()> {
    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO audit_logs(user_id, action, resource_type, resource_id, detail_json, ip, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![user_id, action, resource_type, resource_id, detail_json, ip, now],
        )
        .map_err(db_err)?;
        Ok(())
    })
}

pub fn list_audit_logs(db: &Db, limit: i64, offset: i64) -> AppResult<Vec<serde_json::Value>> {
    db.with_conn(|conn| {
        let mut stmt = conn
            .prepare(
                "SELECT id, user_id, action, resource_type, resource_id, detail_json, ip, created_at
                 FROM audit_logs ORDER BY created_at DESC LIMIT ?1 OFFSET ?2",
            )
            .map_err(db_err)?;
        let rows = stmt
            .query_map(params![limit, offset], |r| {
                Ok(serde_json::json!({
                    "id": r.get::<_, i64>(0)?,
                    "userId": r.get::<_, Option<i64>>(1)?,
                    "action": r.get::<_, String>(2)?,
                    "resourceType": r.get::<_, Option<String>>(3)?,
                    "resourceId": r.get::<_, Option<String>>(4)?,
                    "detail": r.get::<_, Option<String>>(5)?,
                    "ip": r.get::<_, Option<String>>(6)?,
                    "createdAt": r.get::<_, i64>(7)?,
                }))
            })
            .map_err(db_err)?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(db_err)?);
        }
        Ok(out)
    })
}

pub fn require_user_exists(db: &Db, id: i64) -> AppResult<User> {
    find_user_by_id(db, id)?.ok_or_else(|| AppError::NotFound("user not found".into()))
}
