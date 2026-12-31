use gcbot_core::error::{AppError, AppResult};
use gcbot_core::ids::now_ms;
use gcbot_core::models::{order_status, Order, OrderDetail};
use gcbot_goofish::mtops;
use serde_json::{json, Value};

use crate::services::AppServices;
use crate::workflow_engine::WorkflowContext;

pub fn status_key_from_platform(status: i64) -> &'static str {
    match status {
        1 => order_status::PENDING_PAYMENT,
        2 => order_status::PENDING_SHIPMENT,
        3 => order_status::PENDING_RECEIPT,
        4 => order_status::COMPLETED,
        6 => order_status::CLOSED,
        _ => order_status::UNKNOWN,
    }
}

pub fn status_text_from_key(key: &str) -> &'static str {
    match key {
        order_status::PENDING_PAYMENT => "待付款",
        order_status::PAID => "已付款",
        order_status::PENDING_SHIPMENT => "待发货",
        order_status::PENDING_RECEIPT => "待收货",
        order_status::COMPLETED => "交易成功",
        order_status::CLOSED => "已关闭",
        _ => "未知状态",
    }
}

fn parse_price_cents(s: &str) -> Option<i64> {
    let cleaned: String = s
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let val = cleaned.parse::<f64>().ok()?;
    Some((val * 100.0).round() as i64)
}

fn parse_datetime_ms(s: &str) -> Option<i64> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    if let Ok(n) = s.parse::<i64>() {
        return Some(if n < 1_000_000_000_000 { n * 1000 } else { n });
    }
    for fmt in ["%Y-%m-%d %H:%M:%S", "%Y-%m-%d %H:%M", "%Y/%m/%d %H:%M:%S"] {
        if let Ok(dt) = chrono::NaiveDateTime::parse_from_str(s, fmt) {
            return Some(dt.and_utc().timestamp_millis());
        }
    }
    None
}

fn find_order_info_list(order_info_vo: &Value, title: &str) -> Option<String> {
    order_info_vo
        .get("orderInfoList")
        .and_then(|l| l.as_array())
        .and_then(|arr| {
            arr.iter().find_map(|item| {
                if item.get("title").and_then(|t| t.as_str()) == Some(title) {
                    item.get("value")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string())
                } else {
                    None
                }
            })
        })
}

pub fn parse_order_detail(order_id: &str, response: &Value) -> Option<OrderDetail> {
    let data = response.get("data")?;
    let components = data.get("components").and_then(|c| c.as_array());
    let order_info_vo = components
        .and_then(|arr| {
            arr.iter()
                .find(|c| c.get("render").and_then(|r| r.as_str()) == Some("orderInfoVO"))
        })
        .and_then(|c| c.get("data"))
        .cloned()
        .unwrap_or(Value::Null);
    let item_info = order_info_vo
        .get("itemInfo")
        .cloned()
        .unwrap_or(Value::Null);

    let buyer_nickname = find_order_info_list(&order_info_vo, "买家昵称");
    let order_time =
        find_order_info_list(&order_info_vo, "下单时间").and_then(|s| parse_datetime_ms(&s));
    let pay_time =
        find_order_info_list(&order_info_vo, "付款时间").and_then(|s| parse_datetime_ms(&s));
    let ship_time =
        find_order_info_list(&order_info_vo, "发货时间").and_then(|s| parse_datetime_ms(&s));
    let complete_time =
        find_order_info_list(&order_info_vo, "成交时间").and_then(|s| parse_datetime_ms(&s));

    let platform_status = data.get("status").and_then(|v| v.as_i64());
    let status_key = platform_status.map(status_key_from_platform);
    let status_text = data
        .pointer("/utArgs/orderMainTitle")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .or_else(|| status_key.map(|k| status_text_from_key(k).to_string()));

    let price_str = item_info
        .get("price")
        .and_then(|v| {
            v.as_str()
                .map(|s| s.to_string())
                .or_else(|| v.as_f64().map(|f| f.to_string()))
        })
        .or_else(|| {
            order_info_vo
                .pointer("/priceInfo/amount/value")
                .and_then(|v| {
                    v.as_str()
                        .map(|s| s.to_string())
                        .or_else(|| v.as_f64().map(|f| f.to_string()))
                })
        });
    let price_cents = price_str.as_deref().and_then(parse_price_cents);

    Some(OrderDetail {
        order_id: order_id.to_string(),
        item_id: data.get("itemId").and_then(|v| {
            v.as_str()
                .map(|s| s.to_string())
                .or_else(|| v.as_i64().map(|n| n.to_string()))
        }),
        item_title: item_info
            .get("title")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        item_image_url: item_info
            .get("itemMainPictCdnUrl")
            .or_else(|| item_info.get("picUrl"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        price_cents,
        quantity: Some(1),
        buyer_id: data.get("peerUserId").and_then(|v| {
            v.as_str()
                .map(|s| s.to_string())
                .or_else(|| v.as_i64().map(|n| n.to_string()))
        }),
        buyer_nickname,
        platform_status,
        status_key: status_key.map(|s| s.to_string()),
        status_text,
        order_at: order_time,
        pay_at: pay_time,
        ship_at: ship_time,
        complete_at: complete_time,
    })
}

impl AppServices {
    pub fn list_orders(
        &self,
        account_id: Option<&str>,
        status_key: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> AppResult<(Vec<Order>, i64)> {
        let list = self.db.list_orders(account_id, status_key, limit, offset)?;
        let total = self.db.count_orders(account_id, status_key)?;
        Ok((list, total))
    }

    pub fn get_order(&self, order_id: &str) -> AppResult<Order> {
        self.db
            .get_order(order_id)?
            .ok_or_else(|| AppError::NotFound("订单不存在".into()))
    }

    pub async fn sync_order_detail(
        self: &std::sync::Arc<Self>,
        account_id: &str,
        order_id: &str,
        chat_id: Option<&str>,
    ) -> AppResult<Option<Order>> {
        let response = match mtops::fetch_order_detail(
            &self.http,
            self.backend.as_ref(),
            account_id,
            order_id,
        )
        .await
        {
            Ok(v) => v,
            Err(e) => {
                tracing::warn!("[{}] 获取订单 {} 详情失败: {}", account_id, order_id, e);
                return Ok(None);
            }
        };
        let d = parse_order_detail(order_id, &response).unwrap_or_default();
        let old = self.db.get_order(order_id)?;
        let old_status = old.as_ref().map(|o| o.status_key.clone());
        let now = now_ms();

        let conversation_id = old
            .as_ref()
            .and_then(|o| o.conversation_id)
            .or_else(|| {
                chat_id.map(|chat| {
                    self.db
                        .find_or_create_conversation(account_id, chat, None, None, None, now)
                        .map(|c| c.id)
                        .unwrap_or(0)
                })
            })
            .filter(|id| *id > 0);

        let order = Order {
            order_id: order_id.to_string(),
            account_id: account_id.to_string(),
            conversation_id,
            chat_id: chat_id
                .map(|s| s.to_string())
                .or_else(|| old.as_ref().and_then(|o| o.chat_id.clone())),
            item_id: d
                .item_id
                .or_else(|| old.as_ref().and_then(|o| o.item_id.clone())),
            item_title: d
                .item_title
                .or_else(|| old.as_ref().and_then(|o| o.item_title.clone())),
            item_image_url: d
                .item_image_url
                .or_else(|| old.as_ref().and_then(|o| o.item_image_url.clone())),
            price_cents: d
                .price_cents
                .or_else(|| old.as_ref().and_then(|o| o.price_cents)),
            currency: old
                .as_ref()
                .map(|o| o.currency.clone())
                .unwrap_or_else(|| "CNY".into()),
            quantity: d.quantity.unwrap_or(1),
            buyer_id: d
                .buyer_id
                .or_else(|| old.as_ref().and_then(|o| o.buyer_id.clone())),
            buyer_nickname: d
                .buyer_nickname
                .or_else(|| old.as_ref().and_then(|o| o.buyer_nickname.clone())),
            platform_status: d
                .platform_status
                .or_else(|| old.as_ref().and_then(|o| o.platform_status)),
            status_key: d
                .status_key
                .or_else(|| old.as_ref().map(|o| o.status_key.clone()))
                .unwrap_or_else(|| order_status::UNKNOWN.to_string()),
            status_text: d
                .status_text
                .or_else(|| old.as_ref().and_then(|o| o.status_text.clone())),
            order_at: d.order_at.or_else(|| old.as_ref().and_then(|o| o.order_at)),
            pay_at: d.pay_at.or_else(|| old.as_ref().and_then(|o| o.pay_at)),
            ship_at: d.ship_at.or_else(|| old.as_ref().and_then(|o| o.ship_at)),
            complete_at: d
                .complete_at
                .or_else(|| old.as_ref().and_then(|o| o.complete_at)),
            created_at: old.as_ref().map(|o| o.created_at).unwrap_or(now),
            updated_at: now,
        };
        let saved = self.db.upsert_order(&order)?;
        self.emit("order.updated", json!({ "order": saved }));

        // 状态变化触发自动发货/工作流
        let new_status = saved.status_key.as_str();
        if old_status.as_deref() != Some(new_status) {
            let trigger_on = match new_status {
                order_status::PENDING_SHIPMENT => Some("paid"),
                order_status::PENDING_RECEIPT => Some("confirmed"),
                _ => None,
            };
            if let Some(trigger_on) = trigger_on {
                if let Ok(Some(rule)) =
                    self.find_autosell_rule(account_id, saved.item_id.as_deref(), trigger_on)
                {
                    let ctx = WorkflowContext {
                        order_id: saved.order_id.clone(),
                        account_id: account_id.to_string(),
                        item_id: saved.item_id.clone(),
                        rule_id: rule.id,
                        buyer_user_id: saved.buyer_id.clone(),
                        chat_id: saved.chat_id.clone(),
                    };
                    let svc = self.clone();
                    tokio::spawn(async move {
                        if let Err(e) = svc.start_workflow_execution(rule.workflow_id, ctx).await {
                            tracing::warn!("自动工作流启动失败: {e}");
                        }
                    });
                }
            }
        }
        Ok(Some(saved))
    }

    pub async fn refresh_order(
        self: &std::sync::Arc<Self>,
        order_id: &str,
    ) -> AppResult<Option<Order>> {
        let order = self.get_order(order_id)?;
        self.sync_order_detail(&order.account_id, order_id, order.chat_id.as_deref())
            .await
    }

    pub async fn ship_order(&self, order_id: &str, mode: Option<&str>) -> AppResult<()> {
        let order = self.get_order(order_id)?;
        let mode = mode.unwrap_or("virtual");
        let res = if mode == "freeshipping" {
            match (order.item_id.as_deref(), order.buyer_id.as_deref()) {
                (Some(item_id), Some(buyer_id)) => {
                    mtops::free_shipping(
                        &self.http,
                        self.backend.as_ref(),
                        &order.account_id,
                        order_id,
                        item_id,
                        buyer_id,
                    )
                    .await
                }
                _ => {
                    tracing::info!("免拼发货缺少参数，降级为虚拟发货: {order_id}");
                    mtops::confirm_shipment(
                        &self.http,
                        self.backend.as_ref(),
                        &order.account_id,
                        order_id,
                    )
                    .await
                }
            }
        } else {
            mtops::confirm_shipment(
                &self.http,
                self.backend.as_ref(),
                &order.account_id,
                order_id,
            )
            .await
        };
        res.map_err(AppError::BadRequest)?;
        let mut updated = order.clone();
        let now = now_ms();
        updated.ship_at = Some(now);
        updated.updated_at = now;
        self.db.upsert_order(&updated)?;
        Ok(())
    }
}
