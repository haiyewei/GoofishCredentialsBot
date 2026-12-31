use gcbot_core::error::AppResult;
use gcbot_core::models::{Conversation, Message, UserAvatar};
use rusqlite::{params, Row};

use crate::pool::{db_err, Db};

fn row_to_conversation(r: &Row<'_>) -> rusqlite::Result<Conversation> {
    Ok(Conversation {
        id: r.get(0)?,
        account_id: r.get(1)?,
        chat_id: r.get(2)?,
        buyer_id: r.get(3)?,
        buyer_name: r.get(4)?,
        buyer_avatar_url: r.get(5)?,
        last_message: r.get(6)?,
        last_message_at: r.get(7)?,
        unread_count: r.get(8)?,
        created_at: r.get(9)?,
        updated_at: r.get(10)?,
    })
}

const CONV_COLS: &str = "id, account_id, chat_id, buyer_id, buyer_name, buyer_avatar_url, last_message, last_message_at, unread_count, created_at, updated_at";

fn row_to_message(r: &Row<'_>) -> rusqlite::Result<Message> {
    Ok(Message {
        id: r.get(0)?,
        conversation_id: r.get(1)?,
        account_id: r.get(2)?,
        chat_id: r.get(3)?,
        sender_id: r.get(4)?,
        sender_name: r.get(5)?,
        direction: r.get(6)?,
        content: r.get(7)?,
        msg_id: r.get(8)?,
        source: r.get(9)?,
        platform_time_at: r.get(10)?,
        created_at: r.get(11)?,
        message_type: r.get(12)?,
        media_url: r.get(13)?,
    })
}

const MSG_COLS: &str = "id, conversation_id, account_id, chat_id, sender_id, sender_name, direction, content, msg_id, source, platform_time_at, created_at, message_type, media_url";

pub fn list_conversations(
    db: &Db,
    account_id: Option<&str>,
    limit: i64,
    offset: i64,
) -> AppResult<Vec<Conversation>> {
    db.with_conn(|conn| {
        let rows = if let Some(acc) = account_id {
            let sql = format!("SELECT {CONV_COLS} FROM conversations WHERE account_id = ?1 ORDER BY last_message_at DESC LIMIT ?2 OFFSET ?3");
            let mut stmt = conn.prepare(&sql).map_err(db_err)?;
            let mapped = stmt
                .query_map(params![acc, limit, offset], row_to_conversation)
                .map_err(db_err)?;
            mapped.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)?
        } else {
            let sql = format!("SELECT {CONV_COLS} FROM conversations ORDER BY last_message_at DESC LIMIT ?1 OFFSET ?2");
            let mut stmt = conn.prepare(&sql).map_err(db_err)?;
            let mapped = stmt
                .query_map(params![limit, offset], row_to_conversation)
                .map_err(db_err)?;
            mapped.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)?
        };
        Ok(rows)
    })
}

pub fn count_conversations(db: &Db, account_id: Option<&str>) -> AppResult<i64> {
    db.with_conn(|conn| {
        if let Some(acc) = account_id {
            conn.query_row(
                "SELECT COUNT(*) FROM conversations WHERE account_id = ?1",
                params![acc],
                |r| r.get(0),
            )
            .map_err(db_err)
        } else {
            conn.query_row("SELECT COUNT(*) FROM conversations", [], |r| r.get(0))
                .map_err(db_err)
        }
    })
}

pub fn get_conversation(db: &Db, id: i64) -> AppResult<Option<Conversation>> {
    db.with_conn(|conn| {
        let sql = format!("SELECT {CONV_COLS} FROM conversations WHERE id = ?1");
        match conn.query_row(&sql, params![id], row_to_conversation) {
            Ok(c) => Ok(Some(c)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(db_err(e)),
        }
    })
}

pub fn find_or_create_conversation(
    db: &Db,
    account_id: &str,
    chat_id: &str,
    buyer_id: Option<&str>,
    buyer_name: Option<&str>,
    buyer_avatar_url: Option<&str>,
    now: i64,
) -> AppResult<Conversation> {
    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO conversations(account_id, chat_id, buyer_id, buyer_name, buyer_avatar_url, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)
             ON CONFLICT(account_id, chat_id) DO UPDATE SET
               buyer_id = COALESCE(excluded.buyer_id, conversations.buyer_id),
               buyer_name = COALESCE(excluded.buyer_name, conversations.buyer_name),
               buyer_avatar_url = COALESCE(excluded.buyer_avatar_url, conversations.buyer_avatar_url)",
            params![account_id, chat_id, buyer_id, buyer_name, buyer_avatar_url, now],
        )
        .map_err(db_err)?;
        let sql = format!("SELECT {CONV_COLS} FROM conversations WHERE account_id = ?1 AND chat_id = ?2");
        conn.query_row(&sql, params![account_id, chat_id], row_to_conversation)
            .map_err(db_err)
    })
}

pub fn update_conversation_preview(
    db: &Db,
    conversation_id: i64,
    last_message: &str,
    last_message_at: i64,
    unread_increment: i64,
    now: i64,
) -> AppResult<()> {
    db.with_conn(|conn| {
        conn.execute(
            "UPDATE conversations SET last_message = ?2, last_message_at = ?3,
             unread_count = unread_count + ?4, updated_at = ?5 WHERE id = ?1",
            params![
                conversation_id,
                last_message,
                last_message_at,
                unread_increment,
                now
            ],
        )
        .map_err(db_err)?;
        Ok(())
    })
}

pub fn mark_conversation_read(db: &Db, conversation_id: i64, now: i64) -> AppResult<bool> {
    db.with_conn(|conn| {
        let n = conn
            .execute(
                "UPDATE conversations SET unread_count = 0, updated_at = ?2 WHERE id = ?1",
                params![conversation_id, now],
            )
            .map_err(db_err)?;
        Ok(n > 0)
    })
}

pub fn update_conversation_profile(
    db: &Db,
    conversation_id: i64,
    buyer_name: Option<&str>,
    avatar_url: Option<&str>,
    now: i64,
) -> AppResult<()> {
    db.with_conn(|conn| {
        conn.execute(
            "UPDATE conversations SET buyer_name = COALESCE(?2, buyer_name),
             buyer_avatar_url = COALESCE(?3, buyer_avatar_url), updated_at = ?4 WHERE id = ?1",
            params![conversation_id, buyer_name, avatar_url, now],
        )
        .map_err(db_err)?;
        Ok(())
    })
}

pub fn update_conversation_avatar(
    db: &Db,
    conversation_id: i64,
    avatar_url: &str,
    now: i64,
) -> AppResult<()> {
    db.with_conn(|conn| {
        conn.execute(
            "UPDATE conversations SET buyer_avatar_url = ?2, updated_at = ?3 WHERE id = ?1",
            params![conversation_id, avatar_url, now],
        )
        .map_err(db_err)?;
        Ok(())
    })
}

pub struct NewMessage<'a> {
    pub conversation_id: i64,
    pub account_id: &'a str,
    pub chat_id: &'a str,
    pub sender_id: Option<&'a str>,
    pub sender_name: Option<&'a str>,
    pub direction: &'a str,
    pub content: &'a str,
    pub msg_id: Option<&'a str>,
    pub source: &'a str,
    pub platform_time_at: Option<i64>,
    pub raw_json: Option<&'a str>,
    pub created_at: i64,
    pub message_type: &'a str,
    pub media_url: Option<&'a str>,
}

pub fn insert_message(db: &Db, msg: &NewMessage<'_>) -> AppResult<Option<Message>> {
    db.with_conn(|conn| {
        if let Some(mid) = msg.msg_id {
            let exists: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM messages WHERE conversation_id = ?1 AND msg_id = ?2",
                    params![msg.conversation_id, mid],
                    |r| r.get(0),
                )
                .map_err(db_err)?;
            if exists > 0 {
                return Ok(None);
            }
        }
        conn.execute(
            "INSERT INTO messages(conversation_id, account_id, chat_id, sender_id, sender_name, direction,
               content, msg_id, source, platform_time_at, raw_json, created_at, message_type, media_url)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                msg.conversation_id,
                msg.account_id,
                msg.chat_id,
                msg.sender_id,
                msg.sender_name,
                msg.direction,
                msg.content,
                msg.msg_id,
                msg.source,
                msg.platform_time_at,
                msg.raw_json,
                msg.created_at,
                msg.message_type,
                msg.media_url
            ],
        )
        .map_err(db_err)?;
        let id = conn.last_insert_rowid();
        let sql = format!("SELECT {MSG_COLS} FROM messages WHERE id = ?1");
        Ok(Some(
            conn.query_row(&sql, params![id], row_to_message).map_err(db_err)?,
        ))
    })
}

pub fn list_messages(
    db: &Db,
    conversation_id: i64,
    limit: i64,
    before_id: Option<i64>,
) -> AppResult<Vec<Message>> {
    db.with_conn(|conn| {
        let rows: Vec<Message> = if let Some(before) = before_id {
            let sql = format!("SELECT {MSG_COLS} FROM messages WHERE conversation_id = ?1 AND id < ?2 ORDER BY COALESCE(platform_time_at, created_at) DESC, id DESC LIMIT ?3");
            let mut stmt = conn.prepare(&sql).map_err(db_err)?;
            let mapped = stmt
                .query_map(params![conversation_id, before, limit], row_to_message)
                .map_err(db_err)?;
            mapped.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)?
        } else {
            let sql = format!("SELECT {MSG_COLS} FROM messages WHERE conversation_id = ?1 ORDER BY COALESCE(platform_time_at, created_at) DESC, id DESC LIMIT ?2");
            let mut stmt = conn.prepare(&sql).map_err(db_err)?;
            let mapped = stmt
                .query_map(params![conversation_id, limit], row_to_message)
                .map_err(db_err)?;
            mapped.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)?
        };
        let mut out = rows;
        out.reverse();
        Ok(out)
    })
}

pub fn message_exists(
    db: &Db,
    conversation_id: i64,
    direction: &str,
    content: &str,
    media_url: Option<&str>,
    platform_time_at: Option<i64>,
) -> AppResult<bool> {
    db.with_conn(|conn| {
        let count: i64 = match platform_time_at {
            Some(ts) => conn
                .query_row(
                    "SELECT COUNT(*) FROM messages WHERE conversation_id = ?1 AND direction = ?2 AND content = ?3 AND COALESCE(media_url, '') = COALESCE(?4, '') AND COALESCE(platform_time_at, 0) = ?5",
                    params![conversation_id, direction, content, media_url, ts],
                    |r| r.get(0),
                )
                .map_err(db_err)?,
            None => conn
                .query_row(
                    "SELECT COUNT(*) FROM messages WHERE conversation_id = ?1 AND direction = ?2 AND content = ?3 AND COALESCE(media_url, '') = COALESCE(?4, '')",
                    params![conversation_id, direction, content, media_url],
                    |r| r.get(0),
                )
                .map_err(db_err)?,
        };
        Ok(count > 0)
    })
}

pub fn get_user_avatar(db: &Db, user_id: &str) -> AppResult<Option<UserAvatar>> {
    db.with_conn(|conn| {
        match conn.query_row(
            "SELECT user_id, display_name, avatar_url, ip_location, introduction, updated_at
             FROM user_avatars WHERE user_id = ?1",
            params![user_id],
            |r| {
                Ok(UserAvatar {
                    user_id: r.get(0)?,
                    display_name: r.get(1)?,
                    avatar_url: r.get(2)?,
                    ip_location: r.get(3)?,
                    introduction: r.get(4)?,
                    updated_at: r.get(5)?,
                })
            },
        ) {
            Ok(v) => Ok(Some(v)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(db_err(e)),
        }
    })
}

pub fn upsert_user_avatar(db: &Db, avatar: &UserAvatar) -> AppResult<()> {
    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO user_avatars(user_id, display_name, avatar_url, ip_location, introduction, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(user_id) DO UPDATE SET display_name = excluded.display_name,
               avatar_url = excluded.avatar_url, ip_location = excluded.ip_location,
               introduction = excluded.introduction, updated_at = excluded.updated_at",
            params![
                avatar.user_id,
                avatar.display_name,
                avatar.avatar_url,
                avatar.ip_location,
                avatar.introduction,
                avatar.updated_at
            ],
        )
        .map_err(db_err)?;
        Ok(())
    })
}
