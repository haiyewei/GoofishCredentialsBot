use base64::Engine;
use gcbot_core::events::ChatMessage;
use gcbot_core::ids::now_ms;
use serde_json::Value;

use crate::msgpack::decrypt_messagepack;

const SYSTEM_MESSAGES: &[&str] = &[
    "[不想宝贝被砍价?设置不砍价回复  ]",
    "AI正在帮你回复消息，不错过每笔订单",
    "发来一条消息",
    "发来一条新消息",
    "[快给ta一个评价吧~]",
    "[快给ta一个评价吧～]",
    "卖家人不错？送Ta闲鱼小红花",
];

const ORDER_STATUS_MESSAGES: &[&str] = &[
    "[我已拍下，待付款]",
    "[我已付款，等待你发货]",
    "[已付款，待发货]",
    "[你已发货]",
    "[你已发货，请等待买家确认收货]",
    "[买家确认收货，交易成功]",
    "[你已确认收货，交易成功]",
    "[你关闭了订单，钱款已原路退返]",
    "[未付款，买家关闭了订单]",
    "[记得及时确认收货]",
    "已发货",
    "有蚂蚁森林能量可领",
];

pub fn is_system_message(content: &str) -> bool {
    SYSTEM_MESSAGES.contains(&content)
}

pub fn is_order_status_message(content: &str) -> bool {
    ORDER_STATUS_MESSAGES.iter().any(|m| content.contains(m))
}

pub fn decrypt_sync_data(data: &str) -> Option<Value> {
    if let Some(result) = decrypt_messagepack(data) {
        if let Some(msg1) = result.get("1") {
            if let Some(msg10) = msg1.get("10") {
                if msg10.get("reminderContent").is_some() {
                    return Some(result);
                }
            }
        }
    }
    if let Ok(decoded) = base64::engine::general_purpose::STANDARD.decode(data) {
        if let Ok(text) = String::from_utf8(decoded) {
            if let Ok(parsed) = serde_json::from_str::<Value>(&text) {
                if parsed.get("chatType").is_none() && parsed.is_object() {
                    return Some(parsed);
                }
            }
        }
    }
    None
}

fn find_digit_id(s: &str, min_len: usize) -> Option<String> {
    let mut current = String::new();
    let mut best = None;
    for ch in s.chars() {
        if ch.is_ascii_digit() {
            current.push(ch);
        } else {
            if current.len() >= min_len {
                best = Some(current.clone());
            }
            current.clear();
        }
    }
    if current.len() >= min_len {
        best = Some(current);
    }
    best
}

fn extract_order_id_from_url(url: &str) -> Option<String> {
    for key in ["orderId=", "bizOrderId=", "id="] {
        if let Some(idx) = url.find(key) {
            let rest = &url[idx + key.len()..];
            let mut digits = String::new();
            for ch in rest.chars() {
                if ch.is_ascii_digit() {
                    digits.push(ch);
                } else {
                    break;
                }
            }
            if digits.len() >= 15 {
                return Some(digits);
            }
        }
    }
    None
}

/// 从解密后的同步消息提取聊天消息（结构与旧版协议一致）
pub fn extract_chat_message(message: &Value, my_id: &str) -> Option<ChatMessage> {
    let msg1 = message.get("1")?;
    let msg10 = msg1.get("10")?;
    let create_time = value_to_i64(msg1.get("5")).unwrap_or_else(now_ms);
    let sender_name = msg10
        .get("senderNick")
        .and_then(|v| v.as_str())
        .or_else(|| msg10.get("reminderTitle").and_then(|v| v.as_str()))
        .unwrap_or("未知用户")
        .to_string();
    let sender_id = msg10
        .get("senderUserId")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown")
        .to_string();
    let content = msg10
        .get("reminderContent")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let chat_id_raw = value_to_string(msg1.get("2")).unwrap_or_default();
    let chat_id = chat_id_raw.split('@').next().unwrap_or("").to_string();

    let mut msg_id: Option<String> = None;
    let mut order_id: Option<String> = None;
    let mut order_status: Option<String> = None;

    if let Some(ext_json) = msg10.get("extJson").and_then(|v| v.as_str()) {
        if let Ok(ext) = serde_json::from_str::<Value>(ext_json) {
            msg_id = ext
                .get("messageId")
                .or_else(|| ext.get("msg_id"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            if let Some(update_key) = ext.get("updateKey").and_then(|v| v.as_str()) {
                for part in update_key.split(':') {
                    if part.len() >= 15 && part.chars().all(|c| c.is_ascii_digit()) {
                        order_id = Some(part.to_string());
                        break;
                    }
                }
            }
        }
    }

    if let Some(biz_tag) = msg10.get("bizTag").and_then(|v| v.as_str()) {
        if let Ok(tag) = serde_json::from_str::<Value>(biz_tag) {
            order_status = tag
                .get("taskName")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
        }
    }

    if order_id.is_none() {
        if let Some(url) = msg10.get("reminderUrl").and_then(|v| v.as_str()) {
            order_id = extract_order_id_from_url(url);
        }
    }

    if order_id.is_none() {
        if let Some(msg6) = msg1.get("6") {
            if let Some(msg63) = msg6.get("3") {
                if let Some(card_json) = msg63.get("5").and_then(|v| v.as_str()) {
                    if let Ok(card) = serde_json::from_str::<Value>(card_json) {
                        if let Some(id) = card
                            .pointer("/tip/argInfo/args/orderId")
                            .and_then(|v| v.as_str())
                        {
                            if id.len() >= 15 && id.chars().all(|c| c.is_ascii_digit()) {
                                order_id = Some(id.to_string());
                            }
                        }
                        if order_id.is_none() {
                            if let Some(url) = card
                                .pointer("/dxCard/item/main/targetUrl")
                                .and_then(|v| v.as_str())
                            {
                                order_id = extract_order_id_from_url(url);
                            }
                        }
                        if order_id.is_none() {
                            if let Some(url) = card
                                .pointer("/dxCard/item/main/exContent/button/targetUrl")
                                .and_then(|v| v.as_str())
                            {
                                order_id = find_digit_id(url, 15);
                            }
                        }
                        if order_id.is_none() {
                            if let Some(url) = card
                                .pointer(
                                    "/dynamicOperation/changeContent/dxCard/item/main/targetUrl",
                                )
                                .and_then(|v| v.as_str())
                            {
                                order_id = extract_order_id_from_url(url);
                            }
                        }
                        if order_id.is_none() {
                            if let Some(url) = card
                                .pointer("/dynamicOperation/changeContent/dxCard/item/main/exContent/button/targetUrl")
                                .and_then(|v| v.as_str())
                            {
                                order_id = find_digit_id(url, 15);
                            }
                        }
                    }
                }
            }
        }
    }

    let is_order_message = is_order_status_message(&content);
    if sender_id == my_id && !is_order_message {
        return None;
    }
    if is_system_message(&content) {
        return None;
    }
    if content.trim().is_empty() || chat_id.is_empty() {
        return None;
    }

    Some(ChatMessage {
        account_id: String::new(),
        chat_id,
        sender_id,
        sender_name,
        content,
        msg_id,
        platform_time_at: Some(create_time),
        order_id,
        order_status,
        is_order_message,
    })
}

fn value_to_i64(v: Option<&Value>) -> Option<i64> {
    match v? {
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)),
        Value::String(s) => s.parse::<i64>().ok(),
        _ => None,
    }
}

fn value_to_string(v: Option<&Value>) -> Option<String> {
    match v? {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn extracts_message_and_order_id() {
        let message = json!({
            "1": {
                "2": "chat123@goofish",
                "5": 1700000000000i64,
                "10": {
                    "senderNick": "买家A",
                    "senderUserId": "buyer1",
                    "reminderContent": "[我已付款，等待你发货]",
                    "extJson": "{\"messageId\":\"m1\",\"updateKey\":\"chat:1234567890123456:20:PAID:1\"}"
                }
            }
        });
        let msg = extract_chat_message(&message, "seller1").unwrap();
        assert_eq!(msg.chat_id, "chat123");
        assert_eq!(msg.order_id.as_deref(), Some("1234567890123456"));
        assert!(msg.is_order_message);
        assert_eq!(msg.msg_id.as_deref(), Some("m1"));
    }

    #[test]
    fn filters_own_messages() {
        let message = json!({
            "1": {
                "2": "chat123@goofish",
                "5": 1700000000000i64,
                "10": {
                    "senderNick": "我",
                    "senderUserId": "seller1",
                    "reminderContent": "你好"
                }
            }
        });
        assert!(extract_chat_message(&message, "seller1").is_none());
    }
}
