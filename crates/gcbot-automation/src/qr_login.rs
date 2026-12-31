use gcbot_core::error::{AppError, AppResult};
use gcbot_core::ids::{new_id, now_ms};
use gcbot_core::models::AccountView;
use gcbot_goofish::qr_login::{QrLoginSession, QrPollResult};
use serde_json::{json, Value};

use crate::accounts::needs_profile_refresh;
use crate::services::AppServices;

pub const QR_TTL_MS: i64 = 180_000;

pub struct PendingQrLogin {
    pub session: QrLoginSession,
    pub name: Option<String>,
    pub created_at: i64,
}

fn clean_name(name: Option<&str>) -> Option<String> {
    name.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

impl AppServices {
    pub async fn start_qr_login(&self, name: Option<&str>) -> AppResult<Value> {
        let now = now_ms();
        {
            let mut guard = self
                .qr_sessions
                .lock()
                .map_err(|_| AppError::Internal("二维码会话锁异常".into()))?;
            guard.retain(|_, v| now - v.created_at <= QR_TTL_MS);
            if guard.len() >= 8 {
                return Err(AppError::BadRequest(
                    "二维码会话数量已达上限，请稍后再试".into(),
                ));
            }
        }
        let (session, code_content) = QrLoginSession::start()
            .await
            .map_err(AppError::BadRequest)?;
        let id = new_id();
        {
            let mut guard = self
                .qr_sessions
                .lock()
                .map_err(|_| AppError::Internal("二维码会话锁异常".into()))?;
            guard.insert(
                id.clone(),
                PendingQrLogin {
                    session,
                    name: clean_name(name),
                    created_at: now,
                },
            );
        }
        Ok(json!({
            "sessionId": id,
            "codeContent": code_content,
            "expiresInSeconds": QR_TTL_MS / 1000,
        }))
    }

    pub async fn poll_qr_login(&self, session_id: &str, name: Option<&str>) -> AppResult<Value> {
        let pending = {
            let mut guard = self
                .qr_sessions
                .lock()
                .map_err(|_| AppError::Internal("二维码会话锁异常".into()))?;
            guard.remove(session_id)
        };
        let Some(mut pending) = pending else {
            return Ok(json!({ "status": "expired", "message": "二维码已过期，请重新生成" }));
        };
        let now = now_ms();
        if now - pending.created_at > QR_TTL_MS {
            return Ok(json!({ "status": "expired", "message": "二维码已过期，请重新生成" }));
        }
        if let Some(clean) = clean_name(name) {
            pending.name = Some(clean);
        }

        let poll_result = pending.session.poll().await.map_err(AppError::BadRequest)?;
        match poll_result {
            QrPollResult::Waiting => {
                self.reinsert_qr(session_id, pending)?;
                Ok(json!({ "status": "waiting", "message": "等待扫码" }))
            }
            QrPollResult::Scanned => {
                self.reinsert_qr(session_id, pending)?;
                Ok(json!({
                    "status": "scanned",
                    "message": "已扫码，请在手机闲鱼上确认登录"
                }))
            }
            QrPollResult::Expired => {
                Ok(json!({ "status": "expired", "message": "二维码已过期，请重新生成" }))
            }
            QrPollResult::Error(message) => Ok(json!({ "status": "error", "message": message })),
            QrPollResult::Confirmed {
                cookies,
                user_id,
                nickname,
                avatar_url,
            } => {
                let account = self.upsert_qr_account(
                    &cookies,
                    user_id.as_deref(),
                    nickname.as_deref(),
                    avatar_url.as_deref(),
                    pending.name.as_deref(),
                )?;
                // 扫码确认时资料接口可能因缺少 _m_h5_tk 暂时失败，落库后立即用持久化 Cookie 重试一次。
                let account = if needs_profile_refresh(&account.account) {
                    match self.refresh_account_profile(&account.account.id).await {
                        Ok(updated) => updated,
                        Err(e) => {
                            tracing::warn!(
                                "扫码登录后自动获取账号 {} 头像/昵称失败: {e}",
                                account.account.id
                            );
                            account
                        }
                    }
                } else {
                    account
                };
                self.emit(
                    "account.status",
                    json!({ "accountId": account.account.id, "connected": false }),
                );
                Ok(json!({ "status": "confirmed", "account": account }))
            }
        }
    }

    fn reinsert_qr(&self, session_id: &str, pending: PendingQrLogin) -> AppResult<()> {
        let mut guard = self
            .qr_sessions
            .lock()
            .map_err(|_| AppError::Internal("二维码会话锁异常".into()))?;
        guard.insert(session_id.to_string(), pending);
        Ok(())
    }

    fn upsert_qr_account(
        &self,
        cookies: &str,
        user_id: Option<&str>,
        nickname: Option<&str>,
        avatar_url: Option<&str>,
        name: Option<&str>,
    ) -> AppResult<AccountView> {
        let cookies = cookies.trim();
        if cookies.is_empty() {
            return Err(AppError::BadRequest("登录成功但未获取到 Cookie".into()));
        }
        let platform_uid = user_id
            .map(|s| s.to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| gcbot_goofish::cookies::get_user_id_from_cookies(cookies))
            .ok_or_else(|| AppError::BadRequest("Cookie 中缺少必需的 unb 字段".into()))?;
        let now = now_ms();
        let (cipher, nonce) = gcbot_core::security::encrypt_secret(&self.master_key, cookies)?;

        if let Some(existing) = self.db.find_account_by_platform_uid(&platform_uid)? {
            let new_name = name
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| existing.name.clone());
            let new_nickname = nickname
                .map(|s| s.to_string())
                .or_else(|| existing.nickname.clone());
            self.db
                .set_account_cookies(&existing.id, &cipher, &nonce, 1, now)?;
            self.db.update_account(
                &existing.id,
                &new_name,
                Some(&platform_uid),
                new_nickname.as_deref(),
                &existing.remark,
                existing.enabled,
                now,
            )?;
            if avatar_url.is_some() || new_nickname.is_some() {
                self.db.update_account_avatar(
                    &existing.id,
                    new_nickname.as_deref(),
                    avatar_url,
                    now,
                )?;
            }
            return self
                .get_account_view(&existing.id)?
                .ok_or_else(|| AppError::Internal("更新账号后读取失败".into()));
        }

        let default_name = {
            let suffix: String = platform_uid
                .chars()
                .rev()
                .take(4)
                .collect::<String>()
                .chars()
                .rev()
                .collect();
            format!("闲鱼账号-{suffix}")
        };
        let final_name = name
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| nickname.map(|s| s.to_string()).filter(|s| !s.is_empty()))
            .unwrap_or(default_name);
        let id = new_id();
        self.db.create_account(
            &id,
            &final_name,
            Some(&platform_uid),
            nickname,
            "",
            true,
            now,
        )?;
        self.db.set_account_cookies(&id, &cipher, &nonce, 1, now)?;
        if avatar_url.is_some() || nickname.is_some() {
            self.db
                .update_account_avatar(&id, nickname, avatar_url, now)?;
        }
        self.get_account_view(&id)?
            .ok_or_else(|| AppError::Internal("创建账号后读取失败".into()))
    }
}
