use std::sync::Arc;

use gcbot_core::error::AppResult;
use gcbot_core::ids::{new_id, now_ms};
use gcbot_core::models::{Account, AccountStatus, AccountView, GoodsItem};
use gcbot_goofish::{mtops, GoofishBackend};
use serde_json::{json, Value};

use crate::services::AppServices;

pub(crate) fn needs_profile_refresh(account: &Account) -> bool {
    let nickname_missing = account
        .nickname
        .as_deref()
        .map(str::trim)
        .unwrap_or("")
        .is_empty();
    let avatar_missing = account
        .avatar_url
        .as_deref()
        .map(str::trim)
        .unwrap_or("")
        .is_empty();
    nickname_missing || avatar_missing || account.name.starts_with("闲鱼账号-")
}

impl AppServices {
    pub fn list_accounts(&self) -> AppResult<Vec<AccountView>> {
        let accounts = self.db.list_accounts()?;
        let statuses = self.db.list_account_statuses()?;
        let mut out = Vec::new();
        for a in accounts {
            let has_cookies = self.db.has_cookies(&a.id)?;
            let status = statuses
                .get(&a.id)
                .cloned()
                .unwrap_or_else(|| AccountStatus {
                    account_id: a.id.clone(),
                    updated_at: 0,
                    ..Default::default()
                });
            out.push(AccountView {
                account: a,
                status,
                has_cookies,
            });
        }
        Ok(out)
    }

    pub fn get_account_view(&self, id: &str) -> AppResult<Option<AccountView>> {
        let Some(account) = self.db.get_account(id)? else {
            return Ok(None);
        };
        let status = self.db.get_account_status(id)?;
        let has_cookies = self.db.has_cookies(id)?;
        Ok(Some(AccountView {
            account,
            status,
            has_cookies,
        }))
    }

    pub fn create_account(
        &self,
        name: &str,
        cookies: &str,
        remark: Option<&str>,
        enabled: Option<bool>,
    ) -> AppResult<AccountView> {
        let name = name.trim();
        if name.is_empty() {
            return Err(gcbot_core::AppError::BadRequest("账号名称不能为空".into()));
        }
        let cookies = cookies.trim();
        if cookies.is_empty() {
            return Err(gcbot_core::AppError::BadRequest("Cookie 不能为空".into()));
        }
        let unb = gcbot_goofish::cookies::get_user_id_from_cookies(cookies);
        if unb.is_none() {
            return Err(gcbot_core::AppError::BadRequest(
                "Cookie 中缺少必需的 unb 字段".into(),
            ));
        }
        let now = now_ms();
        let id = new_id();
        let _account = self.db.create_account(
            &id,
            name,
            unb.as_deref(),
            None,
            remark.unwrap_or(""),
            enabled.unwrap_or(true),
            now,
        )?;
        let (cipher, nonce) = gcbot_core::security::encrypt_secret(&self.master_key, cookies)?;
        self.db.set_account_cookies(&id, &cipher, &nonce, 1, now)?;
        self.emit(
            "account.status",
            json!({ "accountId": id, "connected": false }),
        );
        self.get_account_view(&id)?
            .ok_or_else(|| gcbot_core::AppError::Internal("account not found after create".into()))
    }

    pub fn update_account(
        &self,
        id: &str,
        name: Option<&str>,
        cookies: Option<&str>,
        remark: Option<&str>,
        enabled: Option<bool>,
    ) -> AppResult<Option<AccountView>> {
        let Some(existing) = self.db.get_account(id)? else {
            return Ok(None);
        };
        let new_name = name.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        let new_name = new_name.as_deref().unwrap_or(&existing.name);
        let mut platform_uid = existing.platform_user_id.clone();
        let now = now_ms();
        if let Some(cookie) = cookies.map(|s| s.trim()).filter(|s| !s.is_empty()) {
            let unb = gcbot_goofish::cookies::get_user_id_from_cookies(cookie);
            if unb.is_none() {
                return Err(gcbot_core::AppError::BadRequest(
                    "Cookie 中缺少必需的 unb 字段".into(),
                ));
            }
            platform_uid = unb;
            let (cipher, nonce) = gcbot_core::security::encrypt_secret(&self.master_key, cookie)?;
            self.db.set_account_cookies(id, &cipher, &nonce, 1, now)?;
        }
        self.db.update_account(
            id,
            new_name,
            platform_uid.as_deref(),
            existing.nickname.as_deref(),
            remark.unwrap_or(&existing.remark),
            enabled.unwrap_or(existing.enabled),
            now,
        )?;
        self.get_account_view(id)
    }

    pub fn delete_account(&self, id: &str) -> AppResult<bool> {
        self.manager.stop_client(id);
        self.db.delete_account(id)
    }

    pub async fn connect_account(&self, id: &str) -> AppResult<()> {
        let Some(account) = self.db.get_account(id)? else {
            return Err(gcbot_core::AppError::NotFound("账号不存在".into()));
        };
        if !account.enabled {
            return Err(gcbot_core::AppError::BadRequest("账号已禁用".into()));
        }
        if !self.db.has_cookies(id)? {
            return Err(gcbot_core::AppError::BadRequest("账号未配置 Cookie".into()));
        }
        let res = self.manager.start_client(id).await;
        if res.is_ok() && needs_profile_refresh(&account) {
            if let Err(e) = self.refresh_account_profile(id).await {
                tracing::warn!("账号 {id} 连接后自动获取头像/昵称失败: {e}");
            }
        }
        self.emit(
            "account.status",
            json!({ "accountId": id, "connected": res.is_ok() }),
        );
        res.map_err(gcbot_core::AppError::BadRequest)
    }

    pub fn disconnect_account(&self, id: &str) -> AppResult<()> {
        if self.db.get_account(id)?.is_none() {
            return Err(gcbot_core::AppError::NotFound("账号不存在".into()));
        }
        self.manager.stop_client(id);
        self.emit(
            "account.status",
            json!({ "accountId": id, "connected": false }),
        );
        Ok(())
    }

    pub async fn restart_account(&self, id: &str) -> AppResult<()> {
        self.disconnect_account(id)?;
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        self.connect_account(id).await
    }

    pub async fn refresh_account_profile(&self, account_id: &str) -> AppResult<AccountView> {
        let Some(account) = self.db.get_account(account_id)? else {
            return Err(gcbot_core::AppError::NotFound("账号不存在".into()));
        };
        let cookies = self
            .backend
            .get_cookies(account_id)
            .ok_or_else(|| gcbot_core::AppError::BadRequest("账号缺少 Cookie".into()))?;
        let profile = mtops::fetch_user_profile(&self.http, self.backend.as_ref(), account_id)
            .await
            .map_err(gcbot_core::AppError::BadRequest)?;
        let now = now_ms();
        let unb = gcbot_goofish::cookies::get_user_id_from_cookies(&cookies);
        let platform_uid = account.platform_user_id.as_deref().or(unb.as_deref());
        let nickname = if profile.0.trim().is_empty() {
            account.nickname.clone()
        } else {
            Some(profile.0.trim().to_string())
        };
        let looks_auto_name = account.name.starts_with("闲鱼账号-")
            || account.name == account.nickname.clone().unwrap_or_default()
            || account.name == account.platform_user_id.clone().unwrap_or_default();
        let new_name = if looks_auto_name {
            nickname.clone().unwrap_or_else(|| account.name.clone())
        } else {
            account.name.clone()
        };
        if platform_uid.is_some() {
            self.db.update_account(
                account_id,
                &new_name,
                platform_uid,
                nickname.as_deref(),
                &account.remark,
                account.enabled,
                now,
            )?;
        }
        self.db.update_account_avatar(
            account_id,
            nickname.as_deref(),
            profile.1.as_deref(),
            now,
        )?;
        self.get_account_view(account_id)?
            .ok_or_else(|| gcbot_core::AppError::Internal("刷新资料后读取账号失败".into()))
    }

    pub async fn fetch_goods(
        &self,
        account_id: &str,
        page: i64,
        page_size: i64,
    ) -> AppResult<Value> {
        let Some(account) = self.db.get_account(account_id)? else {
            return Err(gcbot_core::AppError::NotFound("账号不存在".into()));
        };
        let user_id = account
            .platform_user_id
            .ok_or_else(|| gcbot_core::AppError::BadRequest("账号缺少平台用户 ID".into()))?;
        let data = mtops::fetch_goods_list(
            &self.http,
            self.backend.as_ref(),
            account_id,
            &user_id,
            page,
            page_size,
        )
        .await
        .map_err(gcbot_core::AppError::BadRequest)?;
        let cards = data
            .get("cardList")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        let items: Vec<GoodsItem> = cards
            .iter()
            .map(|card| {
                let card_data = card.get("cardData").cloned().unwrap_or(Value::Null);
                let detail = card_data
                    .get("detailParams")
                    .cloned()
                    .unwrap_or(Value::Null);
                let pic = card_data.get("picInfo").cloned().unwrap_or(Value::Null);
                let price = card_data.get("priceInfo").cloned().unwrap_or(Value::Null);
                GoodsItem {
                    item_id: value_str(&card_data, "id")
                        .or_else(|| value_str(&detail, "itemId"))
                        .unwrap_or_default(),
                    title: value_str(&card_data, "title")
                        .or_else(|| value_str(&detail, "title"))
                        .unwrap_or_default(),
                    price: value_str(&price, "price").or_else(|| value_str(&detail, "soldPrice")),
                    image_url: value_str(&pic, "picUrl").or_else(|| value_str(&detail, "picUrl")),
                    status: card_data
                        .get("itemStatus")
                        .and_then(|v| v.as_i64())
                        .map(|n| n.to_string()),
                }
            })
            .collect();
        Ok(json!({
            "items": items,
            "nextPage": data.get("nextPage").and_then(|v| v.as_bool()).unwrap_or(false),
            "totalCount": data.get("totalCount").and_then(|v| v.as_i64()).unwrap_or(items.len() as i64)
        }))
    }

    pub async fn start_enabled_accounts(self: &Arc<Self>) {
        let accounts = match self.db.list_accounts() {
            Ok(a) => a,
            Err(e) => {
                tracing::error!("load accounts failed: {e}");
                return;
            }
        };
        for account in accounts {
            if !account.enabled {
                continue;
            }
            if !self.db.has_cookies(&account.id).unwrap_or(false) {
                continue;
            }
            let services = self.clone();
            let id = account.id.clone();
            tokio::spawn(async move {
                if let Err(e) = services.connect_account(&id).await {
                    tracing::warn!("账号 {id} 自动连接失败: {e}");
                }
            });
        }
    }
}

fn value_str(v: &Value, key: &str) -> Option<String> {
    match v.get(key)? {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}
