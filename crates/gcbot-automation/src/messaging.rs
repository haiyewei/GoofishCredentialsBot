use std::sync::Arc;

use gcbot_core::error::{AppError, AppResult};
use gcbot_core::ids::now_ms;
use gcbot_core::models::{Conversation, Message};
use gcbot_goofish::IncomingMessage;
use gcbot_storage::NewMessage;
use serde_json::json;

use crate::services::AppServices;

impl AppServices {
    pub fn list_conversations(
        &self,
        account_id: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> AppResult<(Vec<Conversation>, i64)> {
        let list = self.db.list_conversations(account_id, limit, offset)?;
        let total = self.db.count_conversations(account_id)?;
        Ok((list, total))
    }

    pub fn get_conversation(&self, id: i64) -> AppResult<Conversation> {
        self.db
            .get_conversation(id)?
            .ok_or_else(|| AppError::NotFound("会话不存在".into()))
    }

    pub fn list_messages(
        &self,
        conversation_id: i64,
        limit: i64,
        before_id: Option<i64>,
    ) -> AppResult<Vec<Message>> {
        self.get_conversation(conversation_id)?;
        self.db.list_messages(conversation_id, limit, before_id)
    }

    pub fn mark_conversation_read(&self, conversation_id: i64) -> AppResult<bool> {
        self.db.mark_conversation_read(conversation_id, now_ms())
    }

    pub fn send_message(&self, conversation_id: i64, text: &str) -> AppResult<Message> {
        let text = text.trim();
        if text.is_empty() {
            return Err(AppError::BadRequest("消息内容不能为空".into()));
        }
        let conv = self.get_conversation(conversation_id)?;
        let buyer_id = conv
            .buyer_id
            .clone()
            .ok_or_else(|| AppError::BadRequest("会话缺少买家 ID，无法发送消息".into()))?;
        let sent = self
            .manager
            .send_message(&conv.account_id, &conv.chat_id, &buyer_id, text);
        if !sent {
            return Err(AppError::BadRequest("账号未连接，无法发送消息".into()));
        }
        let msg = self.store_outgoing(&conv.account_id, &conv.chat_id, text, "api")?;
        Ok(msg)
    }

    pub fn store_outgoing(
        &self,
        account_id: &str,
        chat_id: &str,
        content: &str,
        source: &str,
    ) -> AppResult<Message> {
        self.store_outgoing_with_media(account_id, chat_id, content, source, "text", None)
    }

    fn store_outgoing_with_media(
        &self,
        account_id: &str,
        chat_id: &str,
        content: &str,
        source: &str,
        message_type: &str,
        media_url: Option<&str>,
    ) -> AppResult<Message> {
        let now = now_ms();
        let conv = self
            .db
            .find_or_create_conversation(account_id, chat_id, None, None, None, now)?;
        let inserted = self
            .db
            .insert_message(&NewMessage {
                conversation_id: conv.id,
                account_id,
                chat_id,
                sender_id: None,
                sender_name: None,
                direction: "out",
                content,
                msg_id: None,
                source,
                platform_time_at: Some(now),
                raw_json: None,
                created_at: now,
                message_type,
                media_url,
            })?
            .ok_or_else(|| AppError::Internal("store outbound message failed".into()))?;
        self.db
            .update_conversation_preview(conv.id, content, now, 0, now)?;
        self.emit(
            "conversation.message",
            json!({ "conversationId": conv.id, "message": inserted }),
        );
        Ok(inserted)
    }

    pub async fn send_image_message(
        &self,
        conversation_id: i64,
        bytes: Vec<u8>,
        filename: &str,
        mime: &str,
    ) -> AppResult<Message> {
        if bytes.is_empty() {
            return Err(AppError::BadRequest("图片内容不能为空".into()));
        }
        let conv = self.get_conversation(conversation_id)?;
        let buyer_id = conv
            .buyer_id
            .clone()
            .ok_or_else(|| AppError::BadRequest("会话缺少买家 ID，无法发送图片".into()))?;
        if !self.manager.is_connected(&conv.account_id) {
            return Err(AppError::BadRequest("账号未连接，无法发送图片".into()));
        }
        let (url, width, height) = gcbot_goofish::mtops::upload_media(
            &self.http,
            self.backend.as_ref(),
            &conv.account_id,
            bytes,
            filename,
            mime,
        )
        .await
        .map_err(AppError::BadRequest)?;
        let sent = self.manager.send_image_message(
            &conv.account_id,
            &conv.chat_id,
            &buyer_id,
            &url,
            width,
            height,
        );
        if !sent {
            return Err(AppError::BadRequest("账号未连接，无法发送图片".into()));
        }
        self.store_outgoing_with_media(
            &conv.account_id,
            &conv.chat_id,
            "[图片]",
            "api",
            "image",
            Some(&url),
        )
    }

    pub async fn start_conversation(
        &self,
        account_id: &str,
        buyer_id: &str,
        item_id: Option<&str>,
        text: Option<&str>,
    ) -> AppResult<(Conversation, Option<Message>)> {
        let account_id = account_id.trim();
        let buyer_id = buyer_id.trim().trim_end_matches("@goofish");
        if account_id.is_empty() {
            return Err(AppError::BadRequest("请选择账号".into()));
        }
        if buyer_id.is_empty() {
            return Err(AppError::BadRequest("买家 ID 不能为空".into()));
        }
        let account = self
            .db
            .get_account(account_id)?
            .ok_or_else(|| AppError::NotFound("账号不存在".into()))?;
        if !self.db.has_cookies(account_id)? {
            return Err(AppError::BadRequest("账号未配置 Cookie".into()));
        }
        if account.platform_user_id.as_deref() == Some(buyer_id) {
            return Err(AppError::BadRequest("不能给自己发送私信".into()));
        }
        if !self.manager.is_connected(account_id) {
            return Err(AppError::BadRequest("账号未连接，无法发起私信".into()));
        }
        let chat_id = self
            .manager
            .create_chat(account_id, buyer_id, item_id)
            .await
            .map_err(AppError::BadRequest)?;
        let now = now_ms();
        let conv = self.db.find_or_create_conversation(
            account_id,
            &chat_id,
            Some(buyer_id),
            None,
            None,
            now,
        )?;
        let mut sent_message = None;
        if let Some(text) = text.map(str::trim).filter(|s| !s.is_empty()) {
            let sent = self
                .manager
                .send_message(account_id, &chat_id, buyer_id, text);
            if !sent {
                return Err(AppError::BadRequest("账号未连接，无法发送消息".into()));
            }
            sent_message = Some(self.store_outgoing(account_id, &chat_id, text, "api")?);
        }
        self.emit(
            "conversation.message",
            json!({ "conversationId": conv.id, "updated": true }),
        );
        let conversation = self.get_conversation(conv.id)?;
        Ok((conversation, sent_message))
    }

    pub async fn sync_conversation_history(
        &self,
        conversation_id: i64,
    ) -> AppResult<(Conversation, usize)> {
        let mut conv = self.get_conversation(conversation_id)?;
        let history = self
            .manager
            .fetch_history(&conv.account_id, &conv.chat_id, 20, 10)
            .await
            .map_err(AppError::BadRequest)?;
        let mut messages = history;
        messages.sort_by_key(|m| m.platform_time_at);
        let now = now_ms();
        if conv
            .buyer_id
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .is_empty()
        {
            if let Some(buyer) = messages.iter().find(|m| {
                m.direction == "in" && !m.sender_id.is_empty() && m.sender_id != "unknown"
            }) {
                conv = self.db.find_or_create_conversation(
                    &conv.account_id,
                    &conv.chat_id,
                    Some(&buyer.sender_id),
                    Some(&buyer.sender_name),
                    None,
                    now,
                )?;
            }
        }
        let mut synced = 0usize;
        let mut latest: Option<(i64, String)> = None;
        for hm in &messages {
            if latest
                .as_ref()
                .map(|(ts, _)| hm.platform_time_at >= *ts)
                .unwrap_or(true)
            {
                latest = Some((hm.platform_time_at, hm.content.clone()));
            }
            if hm.msg_id.is_none()
                && self.db.message_exists(
                    conv.id,
                    &hm.direction,
                    &hm.content,
                    hm.media_url.as_deref(),
                    Some(hm.platform_time_at),
                )?
            {
                continue;
            }
            let inserted = self.db.insert_message(&NewMessage {
                conversation_id: conv.id,
                account_id: &conv.account_id,
                chat_id: &conv.chat_id,
                sender_id: if hm.sender_id == "unknown" {
                    None
                } else {
                    Some(&hm.sender_id)
                },
                sender_name: Some(&hm.sender_name),
                direction: &hm.direction,
                content: &hm.content,
                msg_id: hm.msg_id.as_deref(),
                source: "sync",
                platform_time_at: Some(hm.platform_time_at),
                raw_json: None,
                created_at: now,
                message_type: &hm.message_type,
                media_url: hm.media_url.as_deref(),
            })?;
            if inserted.is_some() {
                synced += 1;
            }
        }
        if let Some((ts, content)) = latest {
            if ts >= conv.last_message_at {
                self.db
                    .update_conversation_preview(conv.id, &content, ts, 0, now)?;
            }
        }
        if synced > 0 {
            self.emit(
                "conversation.message",
                json!({ "conversationId": conv.id, "updated": true }),
            );
        }
        let updated = self.get_conversation(conv.id)?;
        Ok((updated, synced))
    }

    pub async fn handle_incoming(self: &Arc<Self>, incoming: IncomingMessage) -> AppResult<()> {
        let msg = incoming.message;
        let now = now_ms();
        let conv = self.db.find_or_create_conversation(
            &msg.account_id,
            &msg.chat_id,
            Some(&msg.sender_id),
            Some(&msg.sender_name),
            None,
            now,
        )?;

        let inserted = self.db.insert_message(&NewMessage {
            conversation_id: conv.id,
            account_id: &msg.account_id,
            chat_id: &msg.chat_id,
            sender_id: Some(&msg.sender_id),
            sender_name: Some(&msg.sender_name),
            direction: "in",
            content: &msg.content,
            msg_id: msg.msg_id.as_deref(),
            source: "sync",
            platform_time_at: msg.platform_time_at,
            raw_json: None,
            created_at: now,
            message_type: "text",
            media_url: None,
        })?;

        if let Some(message) = inserted {
            self.db
                .update_conversation_preview(conv.id, &message.content, now, 1, now)?;
            self.emit(
                "conversation.message",
                json!({ "conversationId": conv.id, "message": message }),
            );
        }

        if msg.is_order_message {
            if let Some(order_id) = msg.order_id.clone() {
                let svc = self.clone();
                let account_id = msg.account_id.clone();
                let chat_id = msg.chat_id.clone();
                tokio::spawn(async move {
                    let _ = svc
                        .sync_order_detail(&account_id, &order_id, Some(&chat_id))
                        .await;
                });
            }
            return Ok(());
        }

        // 异步获取买家头像与昵称（不阻塞消息处理）
        if !msg.sender_id.is_empty() && msg.sender_id != "unknown" {
            self.spawn_avatar_fetch(msg.account_id.clone(), conv.id, msg.sender_id.clone());
        }

        // 1. 优先检查等待回复的工作流
        let workflow_handled = self
            .handle_user_reply(&msg.account_id, &msg.chat_id, &msg.sender_id, &msg.content)
            .await
            .unwrap_or(false);

        // 2. 自动回复规则
        if !workflow_handled {
            if let Some(reply) = self.check_auto_reply(&msg, conv.id).await? {
                if self
                    .manager
                    .send_message(&msg.account_id, &msg.chat_id, &msg.sender_id, &reply)
                {
                    let _ =
                        self.store_outgoing(&msg.account_id, &msg.chat_id, &reply, "outbound")?;
                } else {
                    tracing::warn!("[{}] 账号未连接，自动回复未发送", msg.account_id);
                }
            }
        }
        Ok(())
    }

    /// 从闲鱼获取对方用户资料并更新会话与缓存
    pub async fn fetch_conversation_profile(
        &self,
        conversation_id: i64,
        account_id: &str,
        user_id: &str,
    ) -> AppResult<Conversation> {
        self.get_conversation(conversation_id)?;
        let base = gcbot_goofish::mtops::fetch_user_head(
            &self.http,
            self.backend.as_ref(),
            account_id,
            user_id,
        )
        .await
        .map_err(AppError::BadRequest)?;
        let display_name = base
            .get("displayName")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let avatar_url = base
            .get("avatar")
            .and_then(|a| {
                a.get("avatar")
                    .and_then(|v| v.as_str())
                    .or_else(|| a.as_str())
                    .map(|s| s.trim().to_string())
            })
            .filter(|s| !s.is_empty())
            .map(|s| {
                if let Some(rest) = s.strip_prefix("http://") {
                    format!("https://{rest}")
                } else {
                    s
                }
            });
        let now = now_ms();
        self.db.update_conversation_profile(
            conversation_id,
            display_name.as_deref(),
            avatar_url.as_deref(),
            now,
        )?;
        let _ = self.db.upsert_user_avatar(&gcbot_core::models::UserAvatar {
            user_id: user_id.to_string(),
            display_name: display_name.clone(),
            avatar_url: avatar_url.clone(),
            ip_location: base
                .get("ipLocation")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
            introduction: base
                .get("introduction")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
            updated_at: now,
        });
        self.get_conversation(conversation_id)
    }

    /// 异步拉取买家资料并更新会话（失败忽略）
    pub fn spawn_avatar_fetch(
        self: &Arc<Self>,
        account_id: String,
        conversation_id: i64,
        user_id: String,
    ) {
        let svc = self.clone();
        tokio::spawn(async move {
            match svc
                .fetch_conversation_profile(conversation_id, &account_id, &user_id)
                .await
            {
                Ok(conversation) => {
                    svc.emit(
                        "conversation.message",
                        serde_json::json!({ "conversationId": conversation.id, "updated": true }),
                    );
                }
                Err(e) => tracing::debug!("获取买家资料失败: {e}"),
            }
        });
    }
}
