use gcbot_core::error::AppResult;
use gcbot_core::models::Order;
use rusqlite::{params, Row};

use crate::pool::{db_err, Db};

fn row_to_order(r: &Row<'_>) -> rusqlite::Result<Order> {
    Ok(Order {
        order_id: r.get(0)?,
        account_id: r.get(1)?,
        conversation_id: r.get(2)?,
        chat_id: r.get(3)?,
        item_id: r.get(4)?,
        item_title: r.get(5)?,
        item_image_url: r.get(6)?,
        price_cents: r.get(7)?,
        currency: r.get(8)?,
        quantity: r.get(9)?,
        buyer_id: r.get(10)?,
        buyer_nickname: r.get(11)?,
        platform_status: r.get(12)?,
        status_key: r.get(13)?,
        status_text: r.get(14)?,
        order_at: r.get(15)?,
        pay_at: r.get(16)?,
        ship_at: r.get(17)?,
        complete_at: r.get(18)?,
        created_at: r.get(19)?,
        updated_at: r.get(20)?,
    })
}

const ORDER_COLS: &str = "order_id, account_id, conversation_id, chat_id, item_id, item_title, item_image_url, price_cents, currency, quantity, buyer_id, buyer_nickname, platform_status, status_key, status_text, order_at, pay_at, ship_at, complete_at, created_at, updated_at";

pub fn upsert_order(db: &Db, o: &Order) -> AppResult<Order> {
    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO orders(order_id, account_id, conversation_id, chat_id, item_id, item_title, item_image_url,
               price_cents, currency, quantity, buyer_id, buyer_nickname, platform_status, status_key, status_text,
               order_at, pay_at, ship_at, complete_at, created_at, updated_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21)
             ON CONFLICT(order_id) DO UPDATE SET
               account_id = excluded.account_id,
               conversation_id = COALESCE(excluded.conversation_id, orders.conversation_id),
               chat_id = COALESCE(excluded.chat_id, orders.chat_id),
               item_id = COALESCE(excluded.item_id, orders.item_id),
               item_title = COALESCE(excluded.item_title, orders.item_title),
               item_image_url = COALESCE(excluded.item_image_url, orders.item_image_url),
               price_cents = COALESCE(excluded.price_cents, orders.price_cents),
               currency = excluded.currency,
               quantity = excluded.quantity,
               buyer_id = COALESCE(excluded.buyer_id, orders.buyer_id),
               buyer_nickname = COALESCE(excluded.buyer_nickname, orders.buyer_nickname),
               platform_status = COALESCE(excluded.platform_status, orders.platform_status),
               status_key = excluded.status_key,
               status_text = COALESCE(excluded.status_text, orders.status_text),
               order_at = COALESCE(excluded.order_at, orders.order_at),
               pay_at = COALESCE(excluded.pay_at, orders.pay_at),
               ship_at = COALESCE(excluded.ship_at, orders.ship_at),
               complete_at = COALESCE(excluded.complete_at, orders.complete_at),
               updated_at = excluded.updated_at",
            params![
                o.order_id,
                o.account_id,
                o.conversation_id,
                o.chat_id,
                o.item_id,
                o.item_title,
                o.item_image_url,
                o.price_cents,
                o.currency,
                o.quantity,
                o.buyer_id,
                o.buyer_nickname,
                o.platform_status,
                o.status_key,
                o.status_text,
                o.order_at,
                o.pay_at,
                o.ship_at,
                o.complete_at,
                o.created_at,
                o.updated_at
            ],
        )
        .map_err(db_err)?;
        let sql = format!("SELECT {ORDER_COLS} FROM orders WHERE order_id = ?1");
        conn.query_row(&sql, params![o.order_id], row_to_order)
            .map_err(db_err)
    })
}

pub fn get_order(db: &Db, order_id: &str) -> AppResult<Option<Order>> {
    db.with_conn(|conn| {
        let sql = format!("SELECT {ORDER_COLS} FROM orders WHERE order_id = ?1");
        match conn.query_row(&sql, params![order_id], row_to_order) {
            Ok(o) => Ok(Some(o)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(db_err(e)),
        }
    })
}

pub fn list_orders(
    db: &Db,
    account_id: Option<&str>,
    status_key: Option<&str>,
    limit: i64,
    offset: i64,
) -> AppResult<Vec<Order>> {
    db.with_conn(|conn| {
        let sql = format!(
            "SELECT {ORDER_COLS} FROM orders
             WHERE (?1 IS NULL OR account_id = ?1) AND (?2 IS NULL OR status_key = ?2)
             ORDER BY created_at DESC LIMIT ?3 OFFSET ?4"
        );
        let mut stmt = conn.prepare(&sql).map_err(db_err)?;
        let mapped = stmt
            .query_map(params![account_id, status_key, limit, offset], row_to_order)
            .map_err(db_err)?;
        mapped.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    })
}

pub fn count_orders(db: &Db, account_id: Option<&str>, status_key: Option<&str>) -> AppResult<i64> {
    db.with_conn(|conn| {
        conn.query_row(
            "SELECT COUNT(*) FROM orders WHERE (?1 IS NULL OR account_id = ?1) AND (?2 IS NULL OR status_key = ?2)",
            params![account_id, status_key],
            |r| r.get(0),
        )
        .map_err(db_err)
    })
}

pub fn count_orders_by_status(db: &Db) -> AppResult<Vec<(String, i64)>> {
    db.with_conn(|conn| {
        let mut stmt = conn
            .prepare("SELECT status_key, COUNT(*) FROM orders GROUP BY status_key")
            .map_err(db_err)?;
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
            .map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    })
}
