use md5::{Digest, Md5};
use rand::Rng;
use uuid::Uuid;

use crate::constants::SIGN_APP_KEY;

pub fn generate_mid() -> String {
    let random_part = rand::thread_rng().gen_range(0..1000);
    let timestamp = chrono::Utc::now().timestamp_millis();
    format!("{random_part}{timestamp} 0")
}

pub fn generate_uuid() -> String {
    Uuid::new_v4().to_string()
}

pub fn generate_device_id(user_id: &str) -> String {
    format!("{}-{}", Uuid::new_v4(), user_id)
}

pub fn generate_sign(timestamp: &str, token: &str, data: &str) -> String {
    let msg = format!("{token}&{timestamp}&{SIGN_APP_KEY}&{data}");
    let mut hasher = Md5::new();
    hasher.update(msg.as_bytes());
    hex::encode(hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_is_stable() {
        let sign = generate_sign("1700000000000", "token", "{\"a\":1}");
        assert_eq!(sign.len(), 32);
        assert_eq!(sign, generate_sign("1700000000000", "token", "{\"a\":1}"));
    }
}
