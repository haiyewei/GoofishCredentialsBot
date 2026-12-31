use gcbot_core::error::AppResult;
use gcbot_core::ids::now_ms;
use gcbot_core::models::default_workflow_definition;
use gcbot_storage::Db;

pub fn bootstrap(db: &Db) -> AppResult<()> {
    let now = now_ms();
    let defaults = [
        ("ai.enabled", "false"),
        ("ai.base_url", "https://api.openai.com/v1"),
        ("ai.model", "gpt-4o-mini"),
        ("ai.system_prompt", ""),
        ("logging.level", "info"),
        ("session.ttl_hours", "168"),
        ("app.timezone", "Asia/Shanghai"),
    ];
    for (key, value) in defaults {
        if db.get_setting(key)?.is_none() {
            db.set_setting(key, value, None, now)?;
        }
    }
    let _ = db.delete_expired_sessions(now);
    if db.count_users()? == 0 {
        tracing::info!("尚未初始化管理员，请访问管理界面完成 /auth/setup");
    }
    if db.list_workflows()?.is_empty() {
        let def = default_workflow_definition();
        db.create_workflow("默认工作流", "触发 -> 发货 -> 标记发货", &def, true, now)?;
        tracing::info!("已创建默认工作流");
    }
    Ok(())
}
