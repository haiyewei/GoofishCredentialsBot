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
    json!({
        "code": 200,
        "headers": {
            "mid": if mid.is_empty() { generate_mid() } else { mid },
            "sid": sid
        }
    })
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
