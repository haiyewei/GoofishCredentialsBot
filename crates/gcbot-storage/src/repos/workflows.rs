use gcbot_core::error::{AppError, AppResult};
use gcbot_core::models::{Workflow, WorkflowDefinition, WorkflowExecution, WorkflowStep};
use rusqlite::{params, Row};
use serde_json::Value;

use crate::pool::{db_err, Db};
use crate::tx::with_tx;

fn row_to_workflow(r: &Row<'_>) -> rusqlite::Result<Workflow> {
    let def_json: String = r.get(3)?;
    let definition: WorkflowDefinition = serde_json::from_str(&def_json).unwrap_or_default();
    Ok(Workflow {
        id: r.get(0)?,
        name: r.get(1)?,
        description: r.get(2)?,
        definition,
        is_default: r.get::<_, i64>(4)? != 0,
        enabled: r.get::<_, i64>(5)? != 0,
        created_at: r.get(6)?,
        updated_at: r.get(7)?,
    })
}

const WF_COLS: &str =
    "id, name, description, definition_json, is_default, enabled, created_at, updated_at";

pub fn list_workflows(db: &Db) -> AppResult<Vec<Workflow>> {
    db.with_conn(|conn| {
        let sql = format!("SELECT {WF_COLS} FROM workflows ORDER BY is_default DESC, id ASC");
        let mut stmt = conn.prepare(&sql).map_err(db_err)?;
        let rows = stmt.query_map([], row_to_workflow).map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    })
}

pub fn get_workflow(db: &Db, id: i64) -> AppResult<Option<Workflow>> {
    db.with_conn(|conn| {
        let sql = format!("SELECT {WF_COLS} FROM workflows WHERE id = ?1");
        match conn.query_row(&sql, params![id], row_to_workflow) {
            Ok(w) => Ok(Some(w)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(db_err(e)),
        }
    })
}

pub fn get_default_workflow(db: &Db) -> AppResult<Option<Workflow>> {
    db.with_conn(|conn| {
        let sql =
            format!("SELECT {WF_COLS} FROM workflows WHERE is_default = 1 AND enabled = 1 LIMIT 1");
        match conn.query_row(&sql, [], row_to_workflow) {
            Ok(w) => Ok(Some(w)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(db_err(e)),
        }
    })
}

pub fn create_workflow(
    db: &Db,
    name: &str,
    description: &str,
    definition: &WorkflowDefinition,
    is_default: bool,
    now: i64,
) -> AppResult<Workflow> {
    db.with_conn(|conn| {
        let json = serde_json::to_string(definition)
            .map_err(|e| AppError::Internal(format!("serialize definition: {e}")))?;
        with_tx(conn, |tx| {
            if is_default {
                tx.execute("UPDATE workflows SET is_default = 0, updated_at = ?1 WHERE is_default = 1", params![now])
                    .map_err(db_err)?;
            }
            tx.execute(
                "INSERT INTO workflows(name, description, definition_json, is_default, enabled, created_at, updated_at)
                 VALUES (?1,?2,?3,?4,1,?5,?5)",
                params![name, description, json, is_default as i64, now],
            )
            .map_err(db_err)?;
            let id = tx.last_insert_rowid();
            let sql = format!("SELECT {WF_COLS} FROM workflows WHERE id = ?1");
            tx.query_row(&sql, params![id], row_to_workflow).map_err(db_err)
        })
    })
}

pub fn update_workflow(
    db: &Db,
    id: i64,
    name: &str,
    description: &str,
    definition: &WorkflowDefinition,
    is_default: bool,
    enabled: bool,
    now: i64,
) -> AppResult<Option<Workflow>> {
    db.with_conn(|conn| {
        let json = serde_json::to_string(definition)
            .map_err(|e| AppError::Internal(format!("serialize definition: {e}")))?;
        with_tx(conn, |tx| {
            let exists: i64 = tx
                .query_row("SELECT COUNT(*) FROM workflows WHERE id = ?1", params![id], |r| r.get(0))
                .map_err(db_err)?;
            if exists == 0 {
                return Ok(None);
            }
            if is_default {
                tx.execute(
                    "UPDATE workflows SET is_default = 0, updated_at = ?1 WHERE is_default = 1 AND id <> ?2",
                    params![now, id],
                )
                .map_err(db_err)?;
            }
            tx.execute(
                "UPDATE workflows SET name = ?2, description = ?3, definition_json = ?4,
                 is_default = ?5, enabled = ?6, updated_at = ?7 WHERE id = ?1",
                params![id, name, description, json, is_default as i64, enabled as i64, now],
            )
            .map_err(db_err)?;
            let sql = format!("SELECT {WF_COLS} FROM workflows WHERE id = ?1");
            Ok(Some(tx.query_row(&sql, params![id], row_to_workflow).map_err(db_err)?))
        })
    })
}

pub fn delete_workflow(db: &Db, id: i64) -> AppResult<bool> {
    db.with_conn(|conn| {
        let is_default: Option<i64> = match conn.query_row(
            "SELECT is_default FROM workflows WHERE id = ?1",
            params![id],
            |r| r.get(0),
        ) {
            Ok(v) => Some(v),
            Err(rusqlite::Error::QueryReturnedNoRows) => None,
            Err(e) => return Err(db_err(e)),
        };
        let Some(is_default) = is_default else {
            return Ok(false);
        };
        if is_default != 0 {
            return Err(AppError::Conflict("默认流程不能删除".into()));
        }
        Ok(conn
            .execute("DELETE FROM workflows WHERE id = ?1", params![id])
            .map_err(db_err)?
            > 0)
    })
}

pub fn set_default_workflow(db: &Db, id: i64, now: i64) -> AppResult<bool> {
    db.with_conn(|conn| {
        with_tx(conn, |tx| {
            let exists: i64 = tx
                .query_row(
                    "SELECT COUNT(*) FROM workflows WHERE id = ?1",
                    params![id],
                    |r| r.get(0),
                )
                .map_err(db_err)?;
            if exists == 0 {
                return Ok(false);
            }
            tx.execute(
                "UPDATE workflows SET is_default = 0, updated_at = ?1 WHERE is_default = 1",
                params![now],
            )
            .map_err(db_err)?;
            tx.execute(
                "UPDATE workflows SET is_default = 1, updated_at = ?2 WHERE id = ?1",
                params![id, now],
            )
            .map_err(db_err)?;
            Ok(true)
        })
    })
}

// -------------------- executions --------------------

fn row_to_execution(r: &Row<'_>) -> rusqlite::Result<WorkflowExecution> {
    let snapshot_json: String = r.get(2)?;
    let snapshot: WorkflowDefinition = serde_json::from_str(&snapshot_json).unwrap_or_default();
    let keywords_json: Option<String> = r.get(8)?;
    let context_json: String = r.get(9)?;
    Ok(WorkflowExecution {
        id: r.get(0)?,
        workflow_id: r.get(1)?,
        workflow_snapshot: Some(snapshot),
        account_id: r.get(3)?,
        order_id: r.get(4)?,
        rule_id: r.get(5)?,
        status: r.get(6)?,
        current_node_id: r.get(7)?,
        waiting_for_reply: r.get::<_, i64>(10)? != 0,
        expected_keywords: keywords_json.and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok()),
        context: serde_json::from_str(&context_json)
            .unwrap_or_else(|_| Value::Object(Default::default())),
        last_error: r.get(11)?,
        started_at: r.get(12)?,
        finished_at: r.get(13)?,
        created_at: r.get(14)?,
        updated_at: r.get(15)?,
    })
}

const EXEC_COLS: &str = "id, workflow_id, workflow_snapshot_json, account_id, order_id, rule_id, status, current_node_id, expected_keywords_json, context_json, waiting_for_reply, last_error, started_at, finished_at, created_at, updated_at";

pub struct NewExecution<'a> {
    pub workflow_id: Option<i64>,
    pub workflow_snapshot: &'a WorkflowDefinition,
    pub account_id: &'a str,
    pub order_id: &'a str,
    pub rule_id: Option<i64>,
    pub current_node_id: Option<&'a str>,
    pub context: &'a Value,
    pub now: i64,
}

pub fn create_execution(db: &Db, e: &NewExecution<'_>) -> AppResult<i64> {
    db.with_conn(|conn| {
        let snapshot = serde_json::to_string(e.workflow_snapshot)
            .map_err(|err| AppError::Internal(err.to_string()))?;
        let context = e.context.to_string();
        conn.execute(
            "INSERT INTO workflow_executions(workflow_id, workflow_snapshot_json, account_id, order_id, rule_id,
               status, current_node_id, context_json, created_at, updated_at, started_at)
             VALUES (?1,?2,?3,?4,?5,'running',?6,?7,?8,?8,?8)",
            params![
                e.workflow_id,
                snapshot,
                e.account_id,
                e.order_id,
                e.rule_id,
                e.current_node_id,
                context,
                e.now
            ],
        )
        .map_err(db_err)?;
        Ok(conn.last_insert_rowid())
    })
}

pub fn get_execution(db: &Db, id: i64) -> AppResult<Option<WorkflowExecution>> {
    db.with_conn(|conn| {
        let sql = format!("SELECT {EXEC_COLS} FROM workflow_executions WHERE id = ?1");
        match conn.query_row(&sql, params![id], row_to_execution) {
            Ok(v) => Ok(Some(v)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(db_err(e)),
        }
    })
}

pub fn has_active_execution(db: &Db, order_id: &str) -> AppResult<bool> {
    db.with_conn(|conn| {
        let n: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM workflow_executions WHERE order_id = ?1 AND status IN ('pending','running','waiting')",
                params![order_id],
                |r| r.get(0),
            )
            .map_err(db_err)?;
        Ok(n > 0)
    })
}

pub fn list_waiting_executions(db: &Db, account_id: &str) -> AppResult<Vec<WorkflowExecution>> {
    db.with_conn(|conn| {
        let sql = format!(
            "SELECT {EXEC_COLS} FROM workflow_executions
             WHERE account_id = ?1 AND status = 'waiting' AND waiting_for_reply = 1 ORDER BY id ASC"
        );
        let mut stmt = conn.prepare(&sql).map_err(db_err)?;
        let rows = stmt
            .query_map(params![account_id], row_to_execution)
            .map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    })
}

pub fn list_executions_by_workflow(
    db: &Db,
    workflow_id: i64,
    limit: i64,
) -> AppResult<Vec<WorkflowExecution>> {
    db.with_conn(|conn| {
        let sql = format!(
            "SELECT {EXEC_COLS} FROM workflow_executions WHERE workflow_id = ?1 ORDER BY created_at DESC LIMIT ?2"
        );
        let mut stmt = conn.prepare(&sql).map_err(db_err)?;
        let rows = stmt
            .query_map(params![workflow_id, limit], row_to_execution)
            .map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    })
}

pub fn list_executions(db: &Db, limit: i64, offset: i64) -> AppResult<Vec<WorkflowExecution>> {
    db.with_conn(|conn| {
        let sql = format!(
            "SELECT {EXEC_COLS} FROM workflow_executions ORDER BY created_at DESC LIMIT ?1 OFFSET ?2"
        );
        let mut stmt = conn.prepare(&sql).map_err(db_err)?;
        let rows = stmt
            .query_map(params![limit, offset], row_to_execution)
            .map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    })
}

pub struct ExecutionUpdate<'a> {
    pub status: &'a str,
    pub current_node_id: Option<&'a str>,
    pub waiting_for_reply: bool,
    pub expected_keywords: Option<&'a [String]>,
    pub last_error: Option<&'a str>,
    pub finished: bool,
    pub now: i64,
}

pub fn update_execution(db: &Db, id: i64, u: &ExecutionUpdate<'_>) -> AppResult<()> {
    db.with_conn(|conn| {
        let keywords = u
            .expected_keywords
            .map(|k| serde_json::to_string(k).unwrap_or_else(|_| "[]".into()));
        conn.execute(
            "UPDATE workflow_executions SET status = ?2, current_node_id = COALESCE(?3, current_node_id),
             waiting_for_reply = ?4, expected_keywords_json = COALESCE(?5, expected_keywords_json),
             last_error = ?6, finished_at = CASE WHEN ?7 = 1 THEN ?8 ELSE finished_at END, updated_at = ?8
             WHERE id = ?1",
            params![
                id,
                u.status,
                u.current_node_id,
                u.waiting_for_reply as i64,
                keywords,
                u.last_error,
                u.finished as i64,
                u.now
            ],
        )
        .map_err(db_err)?;
        Ok(())
    })
}

// -------------------- steps --------------------

fn row_to_step(r: &Row<'_>) -> rusqlite::Result<WorkflowStep> {
    let detail_json: Option<String> = r.get(8)?;
    Ok(WorkflowStep {
        id: r.get(0)?,
        execution_id: r.get(1)?,
        seq: r.get(2)?,
        node_id: r.get(3)?,
        node_type: r.get(4)?,
        status: r.get(5)?,
        output_path: r.get(6)?,
        detail: detail_json.and_then(|s| serde_json::from_str(&s).ok()),
        error_message: r.get(7)?,
        started_at: r.get(9)?,
        finished_at: r.get(10)?,
    })
}

pub fn next_step_seq(db: &Db, execution_id: i64) -> AppResult<i64> {
    db.with_conn(|conn| {
        conn.query_row(
            "SELECT COALESCE(MAX(seq), 0) + 1 FROM workflow_steps WHERE execution_id = ?1",
            params![execution_id],
            |r| r.get(0),
        )
        .map_err(db_err)
    })
}

pub fn add_workflow_step(
    db: &Db,
    execution_id: i64,
    seq: i64,
    node_id: &str,
    node_type: &str,
    status: &str,
    output_path: Option<&str>,
    detail: Option<&Value>,
    error_message: Option<&str>,
    started_at: i64,
    finished_at: Option<i64>,
) -> AppResult<i64> {
    db.with_conn(|conn| {
        let detail_json = detail.map(|v| v.to_string());
        conn.execute(
            "INSERT INTO workflow_steps(execution_id, seq, node_id, node_type, status, output_path, detail_json, error_message, started_at, finished_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            params![
                execution_id,
                seq,
                node_id,
                node_type,
                status,
                output_path,
                detail_json,
                error_message,
                started_at,
                finished_at
            ],
        )
        .map_err(db_err)?;
        Ok(conn.last_insert_rowid())
    })
}

pub fn list_steps(db: &Db, execution_id: i64) -> AppResult<Vec<WorkflowStep>> {
    db.with_conn(|conn| {
        let mut stmt = conn
            .prepare(
                "SELECT id, execution_id, seq, node_id, node_type, status, output_path, error_message, detail_json, started_at, finished_at
                 FROM workflow_steps WHERE execution_id = ?1 ORDER BY seq ASC",
            )
            .map_err(db_err)?;
        let rows = stmt
            .query_map(params![execution_id], row_to_step)
            .map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    })
}
