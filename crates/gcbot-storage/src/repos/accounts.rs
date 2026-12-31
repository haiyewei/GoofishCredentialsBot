use std::collections::HashMap;

use gcbot_core::error::AppResult;
use gcbot_core::models::{Account, AccountStatus};
use rusqlite::{params, Row};

use crate::pool::{db_err, Db};

fn row_to_account(r: &Row<'_>) -> rusqlite::Result<Account> {
    Ok(Account {
        id: r.get(0)?,
        name: r.get(1)?,
        platform_user_id: r.get(2)?,
        nickname: r.get(3)?,
        avatar_url: r.get(4)?,
        enabled: r.get::<_, i64>(5)? != 0,
        remark: r.get(6)?,
        created_at: r.get(7)?,
        updated_at: r.get(8)?,
    })
}

const ACCOUNT_COLS: &str =
    "id, name, platform_user_id, nickname, avatar_url, enabled, remark, created_at, updated_at";

fn row_to_status(r: &Row<'_>) -> rusqlite::Result<AccountStatus> {
    Ok(AccountStatus {
        account_id: r.get(0)?,
        connected: r.get::<_, i64>(1)? != 0,
        last_heartbeat_at: r.get(2)?,
        last_token_refresh_at: r.get(3)?,
        last_error: r.get(4)?,
        connected_at: r.get(5)?,
        updated_at: r.get(6)?,
    })
}

pub fn list_accounts(db: &Db) -> AppResult<Vec<Account>> {
    db.with_conn(|conn| {
        let sql = format!("SELECT {ACCOUNT_COLS} FROM accounts ORDER BY created_at DESC");
        let mut stmt = conn.prepare(&sql).map_err(db_err)?;
        let rows = stmt.query_map([], row_to_account).map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    })
}

pub fn get_account(db: &Db, id: &str) -> AppResult<Option<Account>> {
    db.with_conn(|conn| {
        let sql = format!("SELECT {ACCOUNT_COLS} FROM accounts WHERE id = ?1");
        match conn.query_row(&sql, params![id], row_to_account) {
            Ok(a) => Ok(Some(a)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(db_err(e)),
        }
    })
}

pub fn create_account(
    db: &Db,
    id: &str,
    name: &str,
    platform_user_id: Option<&str>,
    nickname: Option<&str>,
    remark: &str,
    enabled: bool,
    now: i64,
) -> AppResult<Account> {
    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO accounts(id, name, platform_user_id, nickname, remark, enabled, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
            params![id, name, platform_user_id, nickname, remark, enabled as i64, now],
        )
        .map_err(db_err)?;
        conn.execute(
            "INSERT INTO account_status(account_id, connected, updated_at) VALUES (?1, 0, ?2)",
            params![id, now],
        )
        .map_err(db_err)?;
        let sql = format!("SELECT {ACCOUNT_COLS} FROM accounts WHERE id = ?1");
        conn.query_row(&sql, params![id], row_to_account).map_err(db_err)
    })
}

pub fn update_account(
    db: &Db,
    id: &str,
    name: &str,
    platform_user_id: Option<&str>,
    nickname: Option<&str>,
    remark: &str,
    enabled: bool,
    now: i64,
) -> AppResult<Option<Account>> {
    db.with_conn(|conn| {
        let changed = conn
            .execute(
                "UPDATE accounts SET name = ?2, platform_user_id = ?3, nickname = ?4, remark = ?5,
                 enabled = ?6, updated_at = ?7 WHERE id = ?1",
                params![
                    id,
                    name,
                    platform_user_id,
                    nickname,
                    remark,
                    enabled as i64,
                    now
                ],
            )
            .map_err(db_err)?;
        if changed == 0 {
            return Ok(None);
        }
        let sql = format!("SELECT {ACCOUNT_COLS} FROM accounts WHERE id = ?1");
        Ok(Some(
            conn.query_row(&sql, params![id], row_to_account)
                .map_err(db_err)?,
        ))
    })
}

pub fn find_account_by_platform_uid(db: &Db, platform_user_id: &str) -> AppResult<Option<Account>> {
    db.with_conn(|conn| {
        let sql =
            format!("SELECT {ACCOUNT_COLS} FROM accounts WHERE platform_user_id = ?1 LIMIT 1");
        match conn.query_row(&sql, params![platform_user_id], row_to_account) {
            Ok(a) => Ok(Some(a)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(db_err(e)),
        }
    })
}

pub fn delete_account(db: &Db, id: &str) -> AppResult<bool> {
    db.with_conn(|conn| {
        let changed = conn
            .execute("DELETE FROM accounts WHERE id = ?1", params![id])
            .map_err(db_err)?;
        Ok(changed > 0)
    })
}

pub fn set_account_cookies(
    db: &Db,
    account_id: &str,
    ciphertext: &[u8],
    nonce: &[u8],
    key_version: i64,
    now: i64,
) -> AppResult<()> {
    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO account_credentials(account_id, cookie_ciphertext, cookie_nonce, key_version, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(account_id) DO UPDATE SET cookie_ciphertext = excluded.cookie_ciphertext,
               cookie_nonce = excluded.cookie_nonce, key_version = excluded.key_version, updated_at = excluded.updated_at",
            params![account_id, ciphertext, nonce, key_version, now],
        )
        .map_err(db_err)?;
        Ok(())
    })
}

pub fn get_account_cookies(
    db: &Db,
    account_id: &str,
) -> AppResult<Option<(Vec<u8>, Vec<u8>, i64)>> {
    db.with_conn(|conn| {
        match conn.query_row(
            "SELECT cookie_ciphertext, cookie_nonce, key_version FROM account_credentials WHERE account_id = ?1",
            params![account_id],
            |r| Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, Vec<u8>>(1)?, r.get::<_, i64>(2)?)),
        ) {
            Ok(v) => Ok(Some(v)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(db_err(e)),
        }
    })
}

pub fn has_cookies(db: &Db, account_id: &str) -> AppResult<bool> {
    db.with_conn(|conn| {
        let n: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM account_credentials WHERE account_id = ?1",
                params![account_id],
                |r| r.get(0),
            )
            .map_err(db_err)?;
        Ok(n > 0)
    })
}

pub fn get_account_status(db: &Db, account_id: &str) -> AppResult<AccountStatus> {
    db.with_conn(|conn| {
        match conn.query_row(
            "SELECT account_id, connected, last_heartbeat_at, last_token_refresh_at, last_error, connected_at, updated_at
             FROM account_status WHERE account_id = ?1",
            params![account_id],
            row_to_status,
        ) {
            Ok(s) => Ok(s),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(AccountStatus {
                account_id: account_id.to_string(),
                ..Default::default()
            }),
            Err(e) => Err(db_err(e)),
        }
    })
}

pub fn list_account_statuses(db: &Db) -> AppResult<HashMap<String, AccountStatus>> {
    db.with_conn(|conn| {
        let mut stmt = conn
            .prepare(
                "SELECT account_id, connected, last_heartbeat_at, last_token_refresh_at, last_error, connected_at, updated_at
                 FROM account_status",
            )
            .map_err(db_err)?;
        let rows = stmt.query_map([], row_to_status).map_err(db_err)?;
        let mut map = HashMap::new();
        for r in rows {
            let s = r.map_err(db_err)?;
            map.insert(s.account_id.clone(), s);
        }
        Ok(map)
    })
}

pub fn set_connected(
    db: &Db,
    account_id: &str,
    connected: bool,
    error: Option<&str>,
    now: i64,
) -> AppResult<()> {
    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO account_status(account_id, connected, last_error, connected_at, updated_at)
             VALUES (?1, ?2, ?3, CASE WHEN ?2 = 1 THEN ?4 ELSE NULL END, ?4)
             ON CONFLICT(account_id) DO UPDATE SET connected = excluded.connected,
               last_error = excluded.last_error,
               connected_at = CASE WHEN excluded.connected = 1 THEN excluded.connected_at ELSE account_status.connected_at END,
               updated_at = excluded.updated_at",
            params![account_id, connected as i64, error, now],
        )
        .map_err(db_err)?;
        Ok(())
    })
}

pub fn touch_heartbeat(db: &Db, account_id: &str, now: i64) -> AppResult<()> {
    db.with_conn(|conn| {
        conn.execute(
            "UPDATE account_status SET last_heartbeat_at = ?2, updated_at = ?2 WHERE account_id = ?1",
            params![account_id, now],
        )
        .map_err(db_err)?;
        Ok(())
    })
}

pub fn touch_token_refresh(db: &Db, account_id: &str, now: i64) -> AppResult<()> {
    db.with_conn(|conn| {
        conn.execute(
            "UPDATE account_status SET last_token_refresh_at = ?2, updated_at = ?2 WHERE account_id = ?1",
            params![account_id, now],
        )
        .map_err(db_err)?;
        Ok(())
    })
}

pub fn set_account_error(
    db: &Db,
    account_id: &str,
    error: Option<&str>,
    now: i64,
) -> AppResult<()> {
    db.with_conn(|conn| {
        conn.execute(
            "UPDATE account_status SET last_error = ?2, updated_at = ?3 WHERE account_id = ?1",
            params![account_id, error, now],
        )
        .map_err(db_err)?;
        Ok(())
    })
}

pub fn update_account_avatar(
    db: &Db,
    account_id: &str,
    nickname: Option<&str>,
    avatar_url: Option<&str>,
    now: i64,
) -> AppResult<()> {
    db.with_conn(|conn| {
        conn.execute(
            "UPDATE accounts SET nickname = COALESCE(?2, nickname), avatar_url = COALESCE(?3, avatar_url), updated_at = ?4 WHERE id = ?1",
            params![account_id, nickname, avatar_url, now],
        )
        .map_err(db_err)?;
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_connected_updates_status() {
        let db = Db::open(":memory:").unwrap();
        create_account(&db, "a1", "n", Some("u1"), None, "", true, 1).unwrap();
        set_connected(&db, "a1", true, None, 100).unwrap();
        let status = get_account_status(&db, "a1").unwrap();
        assert!(status.connected);
        assert_eq!(status.connected_at, Some(100));
        assert_eq!(status.updated_at, 100);

        set_connected(&db, "a1", false, Some("bye"), 200).unwrap();
        let status = get_account_status(&db, "a1").unwrap();
        assert!(!status.connected);
        assert_eq!(status.connected_at, Some(100));
        assert_eq!(status.last_error.as_deref(), Some("bye"));
    }
}
