use gcbot_core::error::{AppError, AppResult};
use rusqlite::Connection;

/// 在事务中执行闭包；闭包返回 Err 时回滚。
pub fn with_tx<T>(
    conn: &mut Connection,
    f: impl FnOnce(&rusqlite::Transaction<'_>) -> AppResult<T>,
) -> AppResult<T> {
    let tx = conn
        .transaction()
        .map_err(|e| AppError::Internal(format!("begin transaction failed: {e}")))?;
    match f(&tx) {
        Ok(v) => {
            tx.commit()
                .map_err(|e| AppError::Internal(format!("commit failed: {e}")))?;
            Ok(v)
        }
        Err(e) => {
            let _ = tx.rollback();
            Err(e)
        }
    }
}
