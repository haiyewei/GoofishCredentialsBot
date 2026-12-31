use gcbot_core::error::AppResult;
use gcbot_core::ids::now_ms;
use gcbot_core::models::{ApiConfig, AutoSellRule, DeliveryLog};
use serde_json::json;

use crate::services::AppServices;

#[derive(Debug, Clone)]
pub struct DeliveryResult {
    pub success: bool,
    pub content: Option<String>,
    pub error: Option<String>,
    pub rule_name: Option<String>,
}

impl AppServices {
    pub fn find_autosell_rule(
        &self,
        account_id: &str,
        item_id: Option<&str>,
        trigger_on: &str,
    ) -> AppResult<Option<AutoSellRule>> {
        let rules = self.db.list_autosell_rules(Some(account_id))?;
        Ok(rules.into_iter().find(|r| {
            if !r.enabled || r.trigger_on != trigger_on {
                return false;
            }
            match (r.item_id.as_deref(), item_id) {
                (Some(rule_item), Some(item)) if !rule_item.is_empty() => rule_item == item,
                (Some(rule_item), None) if !rule_item.is_empty() => false,
                _ => true,
            }
        }))
    }

    pub async fn process_auto_sell(
        &self,
        account_id: &str,
        order_id: &str,
        item_id: Option<&str>,
        trigger_on: &str,
    ) -> AppResult<DeliveryResult> {
        if self.db.has_delivered(order_id)? {
            return Ok(DeliveryResult {
                success: false,
                content: None,
                error: Some("订单已发货".into()),
                rule_name: None,
            });
        }
        let Some(rule) = self.find_autosell_rule(account_id, item_id, trigger_on)? else {
            return Ok(DeliveryResult {
                success: false,
                content: None,
                error: Some("无匹配规则".into()),
                rule_name: None,
            });
        };

        let result = match rule.delivery_type.as_str() {
            "fixed" => match rule.delivery_content.as_ref().filter(|s| !s.is_empty()) {
                Some(content) => DeliveryResult {
                    success: true,
                    content: Some(content.clone()),
                    error: None,
                    rule_name: Some(rule.name.clone()),
                },
                None => DeliveryResult {
                    success: false,
                    content: None,
                    error: Some("未配置发货内容".into()),
                    rule_name: Some(rule.name.clone()),
                },
            },
            "stock" => {
                let stats = self.db.stock_stats(rule.id)?;
                if stats.available <= 0 {
                    DeliveryResult {
                        success: false,
                        content: None,
                        error: Some("库存不足".into()),
                        rule_name: Some(rule.name.clone()),
                    }
                } else {
                    match self.db.consume_stock(rule.id, order_id, now_ms())? {
                        Some(content) => DeliveryResult {
                            success: true,
                            content: Some(content),
                            error: None,
                            rule_name: Some(rule.name.clone()),
                        },
                        None => DeliveryResult {
                            success: false,
                            content: None,
                            error: Some("库存不足".into()),
                            rule_name: Some(rule.name.clone()),
                        },
                    }
                }
            }
            "api" => match self
                .fetch_delivery_from_api(&rule, account_id, order_id, item_id)
                .await
            {
                Ok(content) => DeliveryResult {
                    success: true,
                    content: Some(content),
                    error: None,
                    rule_name: Some(rule.name.clone()),
                },
                Err(e) => DeliveryResult {
                    success: false,
                    content: None,
                    error: Some(e),
                    rule_name: Some(rule.name.clone()),
                },
            },
            other => DeliveryResult {
                success: false,
                content: None,
                error: Some(format!("未知发货类型: {other}")),
                rule_name: Some(rule.name.clone()),
            },
        };

        let log = DeliveryLog {
            id: 0,
            rule_id: Some(rule.id),
            order_id: Some(order_id.to_string()),
            account_id: Some(account_id.to_string()),
            delivery_type: Some(rule.delivery_type.clone()),
            content_snapshot: result.content.clone(),
            status: if result.success { "success" } else { "failed" }.into(),
            error_message: result.error.clone(),
            created_at: now_ms(),
        };
        self.db.add_delivery_log(&log, now_ms())?;
        self.emit(
            "delivery.completed",
            json!({
                "orderId": order_id,
                "ruleId": rule.id,
                "status": log.status,
                "error": log.error_message
            }),
        );
        Ok(result)
    }

    async fn fetch_delivery_from_api(
        &self,
        rule: &AutoSellRule,
        account_id: &str,
        order_id: &str,
        item_id: Option<&str>,
    ) -> Result<String, String> {
        let Some(config_value) = &rule.api_config else {
            return Err("未配置 API".into());
        };
        let cfg: ApiConfig = serde_json::from_value(config_value.clone())
            .map_err(|e| format!("API 配置无效: {e}"))?;
        validate_outbound_url(&cfg.url)?;
        let mut url = cfg.url.clone();
        let mut body = cfg.body.clone();
        let context = [
            ("orderId", order_id.to_string()),
            ("accountId", account_id.to_string()),
            ("itemId", item_id.unwrap_or("").to_string()),
        ];
        for (key, value) in &context {
            let placeholder = format!("{{{{{key}}}}}");
            url = url.replace(&placeholder, value);
            if let Some(b) = &body {
                body = Some(b.replace(&placeholder, value));
            }
        }
        let method = cfg.method.unwrap_or_else(|| "POST".into()).to_uppercase();
        let mut req = match method.as_str() {
            "GET" => self.http.get(&url),
            "POST" => self.http.post(&url),
            other => return Err(format!("不支持的 API 方法: {other}")),
        };
        if let Some(headers) = &cfg.headers {
            for (k, v) in headers {
                req = req.header(k, v);
            }
        }
        if method == "POST" {
            if let Some(b) = &body {
                req = req
                    .header("content-type", "application/json")
                    .body(b.clone());
            }
        }
        let res = req.send().await.map_err(|e| format!("API 请求失败: {e}"))?;
        if !res.status().is_success() {
            return Err(format!("API 请求失败: {}", res.status()));
        }
        let bytes = res
            .bytes()
            .await
            .map_err(|e| format!("读取 API 响应失败: {e}"))?;
        if bytes.len() > 1024 * 1024 {
            return Err("API 响应过大（超过 1MB）".into());
        }
        let data: serde_json::Value =
            serde_json::from_slice(&bytes).map_err(|e| format!("API 响应不是 JSON: {e}"))?;
        if let Some(field) = cfg.response_field.as_ref().filter(|s| !s.is_empty()) {
            let mut current = &data;
            for part in field.split('.') {
                current = current
                    .get(part)
                    .ok_or_else(|| format!("响应中未找到字段: {field}"))?;
            }
            return Ok(match current {
                serde_json::Value::String(s) => s.clone(),
                other => other.to_string(),
            });
        }
        Ok(match data {
            serde_json::Value::String(s) => s,
            other => other.to_string(),
        })
    }
}

fn validate_outbound_url(raw: &str) -> Result<(), String> {
    let url = url::Url::parse(raw).map_err(|e| format!("API 地址无效: {e}"))?;
    match url.scheme() {
        "http" | "https" => {}
        other => return Err(format!("不支持的 API 协议: {other}")),
    }
    if url.host_str().is_none() {
        return Err("API 地址缺少主机名".into());
    }
    Ok(())
}
