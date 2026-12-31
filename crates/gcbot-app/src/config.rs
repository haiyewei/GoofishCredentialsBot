use std::path::PathBuf;

use gcbot_core::config::AppConfig;
use gcbot_core::error::{AppError, AppResult};
use gcbot_core::security::load_master_key;

pub fn load_config() -> AppResult<AppConfig> {
    dotenvy::dotenv().ok();
    let host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".into());
    let port = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse::<u16>().ok())
        .unwrap_or(18427);
    let data_dir = std::env::var("DATA_DIR").unwrap_or_else(|_| "data".into());
    let db_path = std::env::var("DB_PATH").unwrap_or_else(|_| format!("{data_dir}/app.db"));
    let log_dir = std::env::var("LOG_DIR").unwrap_or_else(|_| "logs".into());
    let log_level = std::env::var("LOG_LEVEL").unwrap_or_else(|_| "info".into());
    let log_retention_days = std::env::var("LOG_RETENTION_DAYS")
        .ok()
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(30);
    let session_ttl_hours = std::env::var("SESSION_TTL_HOURS")
        .ok()
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(168);
    let cookie_secure = std::env::var("COOKIE_SECURE")
        .map(|v| v == "true" || v == "1")
        .unwrap_or(false);
    let trust_proxy = std::env::var("TRUST_PROXY")
        .map(|v| v == "true" || v == "1")
        .unwrap_or(false);
    let require_key = std::env::var("REQUIRE_APP_SECRET_KEY")
        .map(|v| v == "true" || v == "1")
        .unwrap_or(false);

    let (raw_key, dev_key) = match std::env::var("APP_SECRET_KEY") {
        Ok(v) if !v.trim().is_empty() => (v, false),
        _ if require_key => {
            return Err(AppError::BadRequest(
                "已设置 REQUIRE_APP_SECRET_KEY=true，必须显式配置 APP_SECRET_KEY（可用 openssl rand -base64 32 生成）".into(),
            ));
        }
        _ => (load_or_generate_local_key(&data_dir)?, true),
    };
    let master_key = load_master_key(&raw_key);

    Ok(AppConfig {
        host,
        port,
        db_path,
        data_dir,
        log_dir,
        log_level,
        log_retention_days,
        session_ttl_hours,
        master_key: master_key.to_vec(),
        dev_key,
        cookie_secure,
        trust_proxy,
    })
}

fn load_or_generate_local_key(data_dir: &str) -> AppResult<String> {
    let dir = PathBuf::from(data_dir);
    std::fs::create_dir_all(&dir)
        .map_err(|e| AppError::Internal(format!("create data dir: {e}")))?;
    let path = dir.join("master.key");
    if let Ok(existing) = std::fs::read_to_string(&path) {
        if !existing.trim().is_empty() {
            return Ok(existing.trim().to_string());
        }
    }
    use base64::Engine;
    use rand::RngCore;
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    let mut options = std::fs::OpenOptions::new();
    options.create(true).truncate(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(&path)
        .map_err(|e| AppError::Internal(format!("write master key: {e}")))?;
    use std::io::Write;
    file.write_all(encoded.as_bytes())
        .map_err(|e| AppError::Internal(format!("write master key: {e}")))?;
    Ok(encoded)
}

/// 收紧运行时目录/文件权限（Unix）
pub fn harden_runtime_permissions(config: &AppConfig) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fn chmod(path: &std::path::Path, mode: u32) {
            if path.exists() {
                let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode));
            }
        }
        let data_dir = std::path::Path::new(&config.data_dir);
        chmod(data_dir, 0o700);
        let log_dir = std::path::Path::new(&config.log_dir);
        chmod(log_dir, 0o700);
        let db_path = std::path::Path::new(&config.db_path);
        chmod(db_path, 0o600);
        for suffix in ["-wal", "-shm"] {
            chmod(
                &std::path::PathBuf::from(format!("{}{}", config.db_path, suffix)),
                0o600,
            );
        }
        chmod(&data_dir.join("master.key"), 0o600);
        if let Ok(entries) = std::fs::read_dir(log_dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file() {
                    chmod(&p, 0o600);
                }
            }
        }
    }
}
