mod bootstrap;
mod config;
mod shutdown;
mod wiring;

use std::sync::Arc;

use gcbot_api::build_router;
use gcbot_observability::{clean_old_logs, init_logging};
use gcbot_storage::Db;

#[tokio::main]
async fn main() {
    #[cfg(unix)]
    unsafe {
        libc::umask(0o077);
    }
    let config = match config::load_config() {
        Ok(c) => Arc::new(c),
        Err(e) => {
            eprintln!("配置加载失败: {e}");
            std::process::exit(1);
        }
    };
    let _log_guard = init_logging(&config.log_dir, &config.log_level);
    clean_old_logs(&config.log_dir, config.log_retention_days);
    tracing::info!("Goofish Credentials Bot 启动中...");
    if config.dev_key {
        tracing::warn!(
            "未设置 APP_SECRET_KEY，使用数据目录中的 master.key（首次启动自动随机生成，请妥善备份数据卷）"
        );
    }

    let db = match Db::open(&config.db_path) {
        Ok(db) => db,
        Err(e) => {
            tracing::error!("数据库初始化失败: {e}");
            std::process::exit(1);
        }
    };
    config::harden_runtime_permissions(&config);
    if let Err(e) = bootstrap::bootstrap(&db) {
        tracing::error!("初始化失败: {e}");
        std::process::exit(1);
    }

    let state = wiring::build_app_state(db, config.clone());
    let services = state.services.clone();
    let app = build_router(state);

    let addr = config.bind_addr();
    let listener = match tokio::net::TcpListener::bind(&addr).await {
        Ok(l) => l,
        Err(e) => {
            tracing::error!("监听 {addr} 失败: {e}");
            std::process::exit(1);
        }
    };
    tracing::info!("HTTP 服务已启动: http://{addr}");

    // 自动连接启用的账号（不阻塞服务启动）
    services.start_enabled_accounts().await;

    if let Err(e) = axum::serve(listener, app)
        .with_graceful_shutdown(shutdown::shutdown_signal())
        .await
    {
        tracing::error!("服务运行错误: {e}");
    }

    services.manager.stop_all();
    tracing::info!("服务已退出");
}
