use base64::Engine;
use serde_json::{json, Value};

use crate::constants::{APP_KEY, USER_AGENT};
use crate::crypto::{generate_mid, generate_uuid};

pub fn registration_msg(token: &str, device_id: &str) -> Value {
    json!({
        "lwp": "/reg",
        "headers": {
            "cache-header": "app-key token ua wv",
            "app-key": APP_KEY,
            "token": token,
            "ua": USER_AGENT,
            "dt": "j",
            "wv": "im:3,au:3,sy:6",
            "sync": "0,0;0;0;",
            "did": device_id,
            "mid": generate_mid()
        }
    })
}

pub fn sync_status_msg(now_ms: i64) -> Value {
    json!({
        "lwp": "/r/SyncStatus/ackDiff",
        "headers": { "mid": generate_mid() },
        "body": [{
            "pipeline": "sync",
            "tooLong2Tag": "PNM,1",
            "channel": "sync",
            "topic": "sync",
            "highPts": 0,
            "pts": now_ms * 1000,
            "seq": 0,
            "timestamp": now_ms
        }]
    })
}

pub fn heartbeat_msg() -> Value {
    json!({
        "lwp": "/!",
        "headers": { "mid": generate_mid() }
    })
}

pub fn ack_msg(headers: Option<&Value>) -> Value {
    let mid = headers
        .and_then(|h| h.get("mid"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let sid = headers
        .and_then(|h| h.get("sid"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let mut ack = json!({
        "code": 200,
        "headers": {
            "mid": if mid.is_empty() { generate_mid() } else { mid },
            "sid": sid
        }
    });
    if let Some(headers) = headers {
        for key in ["app-key", "ua", "dt"] {
            if let Some(value) = headers.get(key) {
                ack["headers"][key] = value.clone();
            }
        }
    }
    ack
}

pub fn send_message_msg(chat_id: &str, my_id: &str, to_user_id: &str, text: &str) -> Value {
    let text_content = json!({ "contentType": 1, "text": { "text": text } });
    let text_base64 = base64::engine::general_purpose::STANDARD.encode(text_content.to_string());

    json!({
        "lwp": "/r/MessageSend/sendByReceiverScope",
        "headers": { "mid": generate_mid() },
        "body": [
            {
                "uuid": generate_uuid(),
                "cid": format!("{chat_id}@goofish"),
                "conversationType": 1,
                "content": { "contentType": 101, "custom": { "type": 1, "data": text_base64 } },
                "redPointPolicy": 0,
                "extension": { "extJson": "{}" },
                "ctx": { "appVersion": "1.0", "platform": "web" },
                "mtags": {},
                "msgReadStatusSetting": 1
            },
            { "actualReceivers": [format!("{to_user_id}@goofish"), format!("{my_id}@goofish")] }
        ]
    })
}

pub fn send_image_message_msg(
    chat_id: &str,
    my_id: &str,
    to_user_id: &str,
    image_url: &str,
    width: u32,
    height: u32,
) -> Value {
    let image_content = json!({
        "contentType": 2,
        "image": {
            "pics": [{
                "type": 0,
                "url": image_url,
                "width": width,
                "height": height
            }]
        }
    });
    let image_base64 = base64::engine::general_purpose::STANDARD.encode(image_content.to_string());

    json!({
        "lwp": "/r/MessageSend/sendByReceiverScope",
        "headers": { "mid": generate_mid() },
        "body": [
            {
                "uuid": generate_uuid(),
                "cid": format!("{chat_id}@goofish"),
                "conversationType": 1,
                "content": { "contentType": 101, "custom": { "type": 2, "data": image_base64 } },
                "redPointPolicy": 0,
                "extension": { "extJson": "{}" },
                "ctx": { "appVersion": "1.0", "platform": "web" },
                "mtags": {},
                "msgReadStatusSetting": 1
            },
            { "actualReceivers": [format!("{to_user_id}@goofish"), format!("{my_id}@goofish")] }
        ]
    })
}

pub fn list_user_messages_msg(chat_id: &str, cursor: i64, limit: i64, mid: &str) -> Value {
    json!({
        "lwp": "/r/MessageManager/listUserMessages",
        "headers": { "mid": mid },
        "body": [
            format!("{chat_id}@goofish"),
            false,
            cursor,
            limit,
            false
        ]
    })
}

pub fn create_chat_msg(my_id: &str, to_user_id: &str, item_id: Option<&str>, mid: &str) -> Value {
    // 闲鱼要求 pairFirst / pairSecond 按 userId 数值升序排列
    let my_num = my_id.parse::<u64>().ok();
    let to_num = to_user_id.parse::<u64>().ok();
    let my_first = match (my_num, to_num) {
        (Some(a), Some(b)) => a <= b,
        _ => my_id <= to_user_id,
    };
    let (pair_first, pair_second) = if my_first {
        (my_id, to_user_id)
    } else {
        (to_user_id, my_id)
    };
    let extension = json!({
        "itemId": item_id.map(str::trim).unwrap_or(""),
        "orderId": "",
        "source": "",
    });
    json!({
        "lwp": "/r/SingleChatConversation/create",
        "headers": { "mid": mid },
        "body": [{
            "pairFirst": format!("{pair_first}@goofish"),
            "pairSecond": format!("{pair_second}@goofish"),
            "bizType": "1",
            "extension": extension,
            "ctx": { "appVersion": "1.0", "platform": "web" }
        }]
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine;

    #[test]
    fn image_message_encodes_payload() {
        let msg = send_image_message_msg("chat1", "me", "buyer", "https://img/x.png", 320, 240);
        assert_eq!(msg["lwp"], "/r/MessageSend/sendByReceiverScope");
        let data = msg["body"][0]["content"]["custom"]["data"]
            .as_str()
            .unwrap();
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(data)
            .unwrap();
        let payload: Value = serde_json::from_slice(&decoded).unwrap();
        assert_eq!(payload["contentType"], 2);
        assert_eq!(payload["image"]["pics"][0]["url"], "https://img/x.png");
        assert_eq!(payload["image"]["pics"][0]["width"], 320);
        assert_eq!(msg["body"][0]["content"]["custom"]["type"], 2);
    }

    #[test]
    fn create_chat_sorts_pairs_numerically() {
        let msg = create_chat_msg("999", "100", Some("item1"), "mid1");
        assert_eq!(msg["body"][0]["pairFirst"], "100@goofish");
        assert_eq!(msg["body"][0]["pairSecond"], "999@goofish");
        assert_eq!(msg["body"][0]["extension"]["itemId"], "item1");
        let msg2 = create_chat_msg("100", "999", None, "mid2");
        assert_eq!(msg2["body"][0]["pairFirst"], "100@goofish");
        assert_eq!(msg2["body"][0]["extension"]["itemId"], "");
    }

    #[test]
    fn history_request_uses_cursor_and_mid() {
        let msg = list_user_messages_msg("chat1", 123, 20, "mid-x");
        assert_eq!(msg["lwp"], "/r/MessageManager/listUserMessages");
        assert_eq!(msg["headers"]["mid"], "mid-x");
        assert_eq!(msg["body"][0], "chat1@goofish");
        assert_eq!(msg["body"][2], 123);
        assert_eq!(msg["body"][3], 20);
    }
}
