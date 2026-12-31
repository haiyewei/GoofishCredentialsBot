use rand::RngCore;
use sha2::{Digest, Sha256};

/// 生成随机 session token（返回给客户端），数据库仅保存其 SHA-256。
pub fn generate_session_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

pub fn hash_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    hex::encode(digest)
}
