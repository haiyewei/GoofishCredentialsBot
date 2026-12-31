use gcbot_core::error::{AppError, AppResult};
use gcbot_core::models::{AutoReplyRule, AutoSellRule, DeliveryLog, StockItem, StockStats};
use rusqlite::{params, Row};

use crate::pool::{db_err, Db};
use crate::tx::with_tx;

// -------------------- auto reply rules --------------------

fn row_to_ar(r: &Row<'_>) -> rusqlite::Result<AutoReplyRule> {
    Ok(AutoReplyRule {
        id: r.get(0)?,
        account_id: r.get(1)?,
        name: r.get(2)?,
        enabled: r.get::<_, i64>(3)? != 0,
        priority: r.get(4)?,
        match_type: r.get(5)?,
        match_pattern: r.get(6)?,
        reply_content: r.get(7)?,
        exclude_match: r.get::<_, i64>(8)? != 0,
        created_at: r.get(9)?,
        updated_at: r.get(10)?,
    })
}

const AR_COLS: &str = "id, account_id, name, enabled, priority, match_type, match_pattern, reply_content, exclude_match, created_at, updated_at";

pub fn list_autoreply_rules(db: &Db, account_id: Option<&str>) -> AppResult<Vec<AutoReplyRule>> {
    db.with_conn(|conn| {
        let sql = format!(
            "SELECT {AR_COLS} FROM autoreply_rules
             WHERE (?1 IS NULL OR account_id IS NULL OR account_id = ?1)
             ORDER BY priority ASC, id ASC"
        );
        let mut stmt = conn.prepare(&sql).map_err(db_err)?;
        let rows = stmt
            .query_map(params![account_id], row_to_ar)
            .map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    })
}

pub fn get_autoreply_rule(db: &Db, id: i64) -> AppResult<Option<AutoReplyRule>> {
    db.with_conn(|conn| {
        let sql = format!("SELECT {AR_COLS} FROM autoreply_rules WHERE id = ?1");
        match conn.query_row(&sql, params![id], row_to_ar) {
            Ok(r) => Ok(Some(r)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(db_err(e)),
        }
    })
}

pub fn insert_autoreply_rule(db: &Db, r: &AutoReplyRule, now: i64) -> AppResult<AutoReplyRule> {
    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO autoreply_rules(account_id, name, enabled, priority, match_type, match_pattern, reply_content, exclude_match, created_at, updated_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?9)",
            params![
                r.account_id,
                r.name,
                r.enabled as i64,
                r.priority,
                r.match_type,
                r.match_pattern,
                r.reply_content,
                r.exclude_match as i64,
                now
            ],
        )
        .map_err(db_err)?;
        let id = conn.last_insert_rowid();
        let sql = format!("SELECT {AR_COLS} FROM autoreply_rules WHERE id = ?1");
        conn.query_row(&sql, params![id], row_to_ar).map_err(db_err)
    })
}

pub fn update_autoreply_rule(
    db: &Db,
    id: i64,
    r: &AutoReplyRule,
    now: i64,
) -> AppResult<Option<AutoReplyRule>> {
    db.with_conn(|conn| {
        let n = conn
            .execute(
                "UPDATE autoreply_rules SET account_id = ?2, name = ?3, enabled = ?4, priority = ?5,
                 match_type = ?6, match_pattern = ?7, reply_content = ?8, exclude_match = ?9, updated_at = ?10
                 WHERE id = ?1",
                params![
                    id,
                    r.account_id,
                    r.name,
                    r.enabled as i64,
                    r.priority,
                    r.match_type,
                    r.match_pattern,
                    r.reply_content,
                    r.exclude_match as i64,
                    now
                ],
            )
            .map_err(db_err)?;
        if n == 0 {
            return Ok(None);
        }
        let sql = format!("SELECT {AR_COLS} FROM autoreply_rules WHERE id = ?1");
        Ok(Some(conn.query_row(&sql, params![id], row_to_ar).map_err(db_err)?))
    })
}

pub fn delete_autoreply_rule(db: &Db, id: i64) -> AppResult<bool> {
    db.with_conn(|conn| {
        Ok(conn
            .execute("DELETE FROM autoreply_rules WHERE id = ?1", params![id])
            .map_err(db_err)?
            > 0)
    })
}

// -------------------- auto sell rules --------------------

fn row_to_as(r: &Row<'_>) -> rusqlite::Result<AutoSellRule> {
    let api_json: Option<String> = r.get(10)?;
    Ok(AutoSellRule {
        id: r.get(0)?,
        account_id: r.get(1)?,
        name: r.get(2)?,
        enabled: r.get::<_, i64>(3)? != 0,
        priority: r.get(4)?,
        item_id: r.get(5)?,
        trigger_on: r.get(6)?,
        delivery_type: r.get(7)?,
        delivery_content: r.get(8)?,
        workflow_id: r.get::<_, Option<i64>>(9)?,
        api_config: api_json.and_then(|s| serde_json::from_str(&s).ok()),
        created_at: r.get::<_, i64>(11)?,
        updated_at: r.get::<_, i64>(12)?,
    })
}

const AS_SELECT: &str = "id, account_id, name, enabled, priority, item_id, trigger_on, delivery_type, delivery_content, workflow_id, api_config_json, created_at, updated_at";

pub fn list_autosell_rules(db: &Db, account_id: Option<&str>) -> AppResult<Vec<AutoSellRule>> {
    db.with_conn(|conn| {
        let sql = format!(
            "SELECT {AS_SELECT} FROM autosell_rules
             WHERE (?1 IS NULL OR account_id IS NULL OR account_id = ?1)
             ORDER BY priority ASC, id ASC"
        );
        let mut stmt = conn.prepare(&sql).map_err(db_err)?;
        let rows = stmt
            .query_map(params![account_id], row_to_as)
            .map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    })
}

pub fn get_autosell_rule(db: &Db, id: i64) -> AppResult<Option<AutoSellRule>> {
    db.with_conn(|conn| {
        let sql = format!("SELECT {AS_SELECT} FROM autosell_rules WHERE id = ?1");
        match conn.query_row(&sql, params![id], row_to_as) {
            Ok(r) => Ok(Some(r)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(db_err(e)),
        }
    })
}

fn api_json(r: &AutoSellRule) -> Option<String> {
    r.api_config.as_ref().map(|v| v.to_string())
}

pub fn insert_autosell_rule(db: &Db, r: &AutoSellRule, now: i64) -> AppResult<AutoSellRule> {
    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO autosell_rules(account_id, name, enabled, priority, item_id, trigger_on, delivery_type, delivery_content, api_config_json, workflow_id, created_at, updated_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?11)",
            params![
                r.account_id,
                r.name,
                r.enabled as i64,
                r.priority,
                r.item_id,
                r.trigger_on,
                r.delivery_type,
                r.delivery_content,
                api_json(r),
                r.workflow_id,
                now
            ],
        )
        .map_err(db_err)?;
        let id = conn.last_insert_rowid();
        let sql = format!("SELECT {AS_SELECT} FROM autosell_rules WHERE id = ?1");
        conn.query_row(&sql, params![id], row_to_as).map_err(db_err)
    })
}

pub fn update_autosell_rule(
    db: &Db,
    id: i64,
    r: &AutoSellRule,
    now: i64,
) -> AppResult<Option<AutoSellRule>> {
    db.with_conn(|conn| {
        let n = conn
            .execute(
                "UPDATE autosell_rules SET account_id = ?2, name = ?3, enabled = ?4, priority = ?5,
                 item_id = ?6, trigger_on = ?7, delivery_type = ?8, delivery_content = ?9,
                 api_config_json = ?10, workflow_id = ?11, updated_at = ?12 WHERE id = ?1",
                params![
                    id,
                    r.account_id,
                    r.name,
                    r.enabled as i64,
                    r.priority,
                    r.item_id,
                    r.trigger_on,
                    r.delivery_type,
                    r.delivery_content,
                    api_json(r),
                    r.workflow_id,
                    now
                ],
            )
            .map_err(db_err)?;
        if n == 0 {
            return Ok(None);
        }
        let sql = format!("SELECT {AS_SELECT} FROM autosell_rules WHERE id = ?1");
        Ok(Some(
            conn.query_row(&sql, params![id], row_to_as)
                .map_err(db_err)?,
        ))
    })
}

pub fn delete_autosell_rule(db: &Db, id: i64) -> AppResult<bool> {
    db.with_conn(|conn| {
        Ok(conn
            .execute("DELETE FROM autosell_rules WHERE id = ?1", params![id])
            .map_err(db_err)?
            > 0)
    })
}

// -------------------- stock --------------------

fn row_to_stock(r: &Row<'_>) -> rusqlite::Result<StockItem> {
    Ok(StockItem {
        id: r.get(0)?,
        rule_id: r.get(1)?,
        content: r.get(2)?,
        status: r.get(3)?,
        used_order_id: r.get(4)?,
        used_at: r.get(5)?,
        created_at: r.get(6)?,
    })
}

pub fn add_stock_items(db: &Db, rule_id: i64, contents: &[String], now: i64) -> AppResult<usize> {
    db.with_conn(|conn| {
        with_tx(conn, |tx| {
            let mut count = 0;
            for c in contents {
                let trimmed = c.trim();
                if trimmed.is_empty() {
                    continue;
                }
                tx.execute(
                    "INSERT INTO stock_items(rule_id, content, status, created_at) VALUES (?1, ?2, 'available', ?3)",
                    params![rule_id, trimmed, now],
                )
                .map_err(db_err)?;
                count += 1;
            }
            Ok(count)
        })
    })
}

pub fn list_stock(db: &Db, rule_id: i64, status: Option<&str>) -> AppResult<Vec<StockItem>> {
    db.with_conn(|conn| {
        let mut stmt = conn
            .prepare(
                "SELECT id, rule_id, content, status, used_order_id, used_at, created_at
                 FROM stock_items WHERE rule_id = ?1 AND (?2 IS NULL OR status = ?2) ORDER BY id ASC",
            )
            .map_err(db_err)?;
        let rows = stmt
            .query_map(params![rule_id, status], row_to_stock)
            .map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    })
}

pub fn stock_stats(db: &Db, rule_id: i64) -> AppResult<StockStats> {
    db.with_conn(|conn| {
        let mut stats = StockStats::default();
        let mut stmt = conn
            .prepare("SELECT status, COUNT(*) FROM stock_items WHERE rule_id = ?1 GROUP BY status")
            .map_err(db_err)?;
        let rows = stmt
            .query_map(params![rule_id], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
            })
            .map_err(db_err)?;
        for row in rows {
            let (status, count) = row.map_err(db_err)?;
            stats.total += count;
            match status.as_str() {
                "used" => stats.used += count,
                "available" => stats.available += count,
                _ => {}
            }
        }
        Ok(stats)
    })
}

pub fn consume_stock(db: &Db, rule_id: i64, order_id: &str, now: i64) -> AppResult<Option<String>> {
    db.with_conn(|conn| {
        with_tx(conn, |tx| {
            let row: Option<(i64, String)> = match tx.query_row(
                "SELECT id, content FROM stock_items WHERE rule_id = ?1 AND status = 'available' ORDER BY id ASC LIMIT 1",
                params![rule_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            ) {
                Ok(v) => Some(v),
                Err(rusqlite::Error::QueryReturnedNoRows) => None,
                Err(e) => return Err(db_err(e)),
            };
            let Some((id, content)) = row else {
                return Ok(None);
            };
            tx.execute(
                "UPDATE stock_items SET status = 'used', used_order_id = ?2, used_at = ?3 WHERE id = ?1",
                params![id, order_id, now],
            )
            .map_err(db_err)?;
            Ok(Some(content))
        })
    })
}

pub fn clear_stock(db: &Db, rule_id: i64, only_used: bool) -> AppResult<usize> {
    db.with_conn(|conn| {
        let changed = if only_used {
            conn.execute(
                "DELETE FROM stock_items WHERE rule_id = ?1 AND status = 'used'",
                params![rule_id],
            )
            .map_err(db_err)?
        } else {
            conn.execute(
                "DELETE FROM stock_items WHERE rule_id = ?1",
                params![rule_id],
            )
            .map_err(db_err)?
        };
        Ok(changed)
    })
}

pub fn delete_stock_item(db: &Db, id: i64) -> AppResult<bool> {
    db.with_conn(|conn| {
        Ok(conn
            .execute("DELETE FROM stock_items WHERE id = ?1", params![id])
            .map_err(db_err)?
            > 0)
    })
}

// -------------------- delivery logs --------------------

fn row_to_log(r: &Row<'_>) -> rusqlite::Result<DeliveryLog> {
    Ok(DeliveryLog {
        id: r.get(0)?,
        rule_id: r.get(1)?,
        order_id: r.get(2)?,
        account_id: r.get(3)?,
        delivery_type: r.get(4)?,
        content_snapshot: r.get(5)?,
        status: r.get(6)?,
        error_message: r.get(7)?,
        created_at: r.get(8)?,
    })
}

pub fn add_delivery_log(db: &Db, log: &DeliveryLog, now: i64) -> AppResult<i64> {
    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO delivery_logs(rule_id, order_id, account_id, delivery_type, content_snapshot, status, error_message, created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
            params![
                log.rule_id,
                log.order_id,
                log.account_id,
                log.delivery_type,
                log.content_snapshot,
                log.status,
                log.error_message,
                now
            ],
        )
        .map_err(db_err)?;
        Ok(conn.last_insert_rowid())
    })
}

pub fn list_delivery_logs(db: &Db, limit: i64, offset: i64) -> AppResult<Vec<DeliveryLog>> {
    db.with_conn(|conn| {
        let mut stmt = conn
            .prepare(
                "SELECT id, rule_id, order_id, account_id, delivery_type, content_snapshot, status, error_message, created_at
                 FROM delivery_logs ORDER BY created_at DESC LIMIT ?1 OFFSET ?2",
            )
            .map_err(db_err)?;
        let rows = stmt
            .query_map(params![limit, offset], row_to_log)
            .map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    })
}

pub fn has_delivered(db: &Db, order_id: &str) -> AppResult<bool> {
    db.with_conn(|conn| {
        let n: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM delivery_logs WHERE order_id = ?1 AND status = 'success'",
                params![order_id],
                |r| r.get(0),
            )
            .map_err(db_err)?;
        Ok(n > 0)
    })
}

pub fn require_rule_exists(db: &Db, id: i64) -> AppResult<()> {
    let rule = get_autosell_rule(db, id)?;
    if rule.is_none() {
        return Err(AppError::NotFound("autosell rule not found".into()));
    }
    Ok(())
}
