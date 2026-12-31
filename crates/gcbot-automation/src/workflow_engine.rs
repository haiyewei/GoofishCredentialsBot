use gcbot_core::error::{AppError, AppResult};
use gcbot_core::ids::now_ms;
use gcbot_core::models::{WorkflowDefinition, WorkflowNode, WorkflowStep};
use gcbot_storage::{ExecutionUpdate, NewExecution};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::condition::{cfg_i64, cfg_str, eval_condition_expression};
use crate::services::AppServices;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowContext {
    pub order_id: String,
    pub account_id: String,
    pub item_id: Option<String>,
    pub rule_id: i64,
    pub buyer_user_id: Option<String>,
    pub chat_id: Option<String>,
}

struct NodeOutcome {
    status: &'static str,
    output: Option<String>,
    detail: Option<Value>,
    error: Option<String>,
    waiting: bool,
    expected_keywords: Option<Vec<String>>,
}

impl NodeOutcome {
    fn ok(output: &str, detail: Option<Value>) -> Self {
        Self {
            status: "success",
            output: Some(output.to_string()),
            detail,
            error: None,
            waiting: false,
            expected_keywords: None,
        }
    }
    fn fail(message: impl Into<String>) -> Self {
        Self {
            status: "failed",
            output: None,
            detail: None,
            error: Some(message.into()),
            waiting: false,
            expected_keywords: None,
        }
    }
}

fn default_keywords() -> Vec<String> {
    vec!["确认".into(), "同意".into(), "好的".into(), "ok".into()]
}

fn find_next_node(definition: &WorkflowDefinition, node_id: &str, output: &str) -> Option<String> {
    definition
        .edges
        .iter()
        .find(|e| e.from == node_id && e.from_port == output)
        .map(|e| e.to.clone())
}

fn keyword_list_from_value(v: Option<&Value>) -> Option<Vec<String>> {
    let arr = v?.as_array()?;
    let list: Vec<String> = arr
        .iter()
        .filter_map(|x| x.as_str().map(|s| s.trim().to_string()))
        .filter(|s| !s.is_empty())
        .collect();
    if list.is_empty() {
        None
    } else {
        Some(list)
    }
}

impl AppServices {
    pub async fn start_workflow_execution(
        &self,
        workflow_id: Option<i64>,
        ctx: WorkflowContext,
    ) -> AppResult<i64> {
        if self.db.has_active_execution(&ctx.order_id)? {
            return Err(AppError::Conflict("流程已在执行中".into()));
        }
        let workflow = match workflow_id {
            Some(id) => self.db.get_workflow(id)?,
            None => self.db.get_default_workflow()?,
        };
        let Some(workflow) = workflow else {
            return self.execute_default_flow(ctx).await;
        };
        let Some(trigger) = workflow
            .definition
            .nodes
            .iter()
            .find(|n| n.node_type == "trigger")
        else {
            return Err(AppError::BadRequest("流程配置错误：缺少触发节点".into()));
        };
        let trigger_id = trigger.id.clone();
        let context_value = serde_json::to_value(&ctx)
            .map_err(|e| AppError::Internal(format!("serialize context: {e}")))?;
        let now = now_ms();
        let exec_id = self.db.create_execution(&NewExecution {
            workflow_id: Some(workflow.id),
            workflow_snapshot: &workflow.definition,
            account_id: &ctx.account_id,
            order_id: &ctx.order_id,
            rule_id: Some(ctx.rule_id),
            current_node_id: Some(&trigger_id),
            context: &context_value,
            now,
        })?;
        self.emit(
            "workflow.execution",
            json!({
                "executionId": exec_id,
                "workflowId": workflow.id,
                "orderId": ctx.order_id,
                "status": "running"
            }),
        );
        self.execute_from_node(exec_id, &workflow.definition, &trigger_id, ctx)
            .await?;
        Ok(exec_id)
    }

    async fn execute_default_flow(&self, ctx: WorkflowContext) -> AppResult<i64> {
        let rule = self
            .db
            .get_autosell_rule(ctx.rule_id)?
            .ok_or_else(|| AppError::NotFound("发货规则不存在".into()))?;
        let result = self
            .process_auto_sell(
                &ctx.account_id,
                &ctx.order_id,
                ctx.item_id.as_deref(),
                &rule.trigger_on,
            )
            .await?;
        if !result.success {
            return Err(AppError::BadRequest(
                result.error.unwrap_or_else(|| "自动发货失败".into()),
            ));
        }
        if let Some(content) = result.content {
            if let (Some(chat_id), Some(buyer_id)) =
                (ctx.chat_id.as_deref(), ctx.buyer_user_id.as_deref())
            {
                if self
                    .manager
                    .send_message(&ctx.account_id, chat_id, buyer_id, &content)
                {
                    let _ = self.store_outgoing(&ctx.account_id, chat_id, &content, "outbound");
                }
            }
        }
        if rule.trigger_on == "paid" {
            gcbot_goofish::mtops::confirm_shipment(
                &self.http,
                self.backend.as_ref(),
                &ctx.account_id,
                &ctx.order_id,
            )
            .await
            .map_err(AppError::BadRequest)?;
        }
        Ok(0)
    }

    async fn execute_from_node(
        &self,
        execution_id: i64,
        definition: &WorkflowDefinition,
        start_node_id: &str,
        ctx: WorkflowContext,
    ) -> AppResult<()> {
        let mut current = Some(start_node_id.to_string());
        while let Some(node_id) = current {
            let Some(node) = definition.nodes.iter().find(|n| n.id == node_id).cloned() else {
                let now = now_ms();
                self.db.update_execution(
                    execution_id,
                    &ExecutionUpdate {
                        status: "failed",
                        current_node_id: Some(&node_id),
                        waiting_for_reply: false,
                        expected_keywords: None,
                        last_error: Some("节点不存在"),
                        finished: true,
                        now,
                    },
                )?;
                return Ok(());
            };

            let started_at = now_ms();
            let outcome = self.execute_node(&node, &ctx).await;
            let finished_at = now_ms();
            let seq = self.db.next_step_seq(execution_id)?;
            self.db.add_workflow_step(
                execution_id,
                seq,
                &node.id,
                &node.node_type,
                outcome.status,
                outcome.output.as_deref(),
                outcome.detail.as_ref(),
                outcome.error.as_deref(),
                started_at,
                Some(finished_at),
            )?;

            if outcome.waiting {
                let keywords = outcome.expected_keywords.clone();
                self.db.update_execution(
                    execution_id,
                    &ExecutionUpdate {
                        status: "waiting",
                        current_node_id: Some(&node.id),
                        waiting_for_reply: true,
                        expected_keywords: keywords.as_deref(),
                        last_error: None,
                        finished: false,
                        now: finished_at,
                    },
                )?;
                self.emit(
                    "workflow.execution",
                    json!({ "executionId": execution_id, "status": "waiting", "nodeId": node.id }),
                );
                return Ok(());
            }

            if outcome.status == "failed" {
                self.db.update_execution(
                    execution_id,
                    &ExecutionUpdate {
                        status: "failed",
                        current_node_id: Some(&node.id),
                        waiting_for_reply: false,
                        expected_keywords: None,
                        last_error: outcome.error.as_deref(),
                        finished: true,
                        now: finished_at,
                    },
                )?;
                self.emit(
                    "workflow.execution",
                    json!({ "executionId": execution_id, "status": "failed", "error": outcome.error }),
                );
                return Ok(());
            }

            self.db.update_execution(
                execution_id,
                &ExecutionUpdate {
                    status: "running",
                    current_node_id: Some(&node.id),
                    waiting_for_reply: false,
                    expected_keywords: None,
                    last_error: None,
                    finished: false,
                    now: finished_at,
                },
            )?;

            let output = outcome.output.unwrap_or_else(|| "output_1".into());
            let next = find_next_node(definition, &node.id, &output);
            match next {
                Some(next_id) => current = Some(next_id),
                None => {
                    self.db.update_execution(
                        execution_id,
                        &ExecutionUpdate {
                            status: "completed",
                            current_node_id: Some(&node.id),
                            waiting_for_reply: false,
                            expected_keywords: None,
                            last_error: None,
                            finished: true,
                            now: finished_at,
                        },
                    )?;
                    self.emit(
                        "workflow.execution",
                        json!({ "executionId": execution_id, "status": "completed" }),
                    );
                    return Ok(());
                }
            }
        }
        Ok(())
    }

    async fn execute_node(&self, node: &WorkflowNode, ctx: &WorkflowContext) -> NodeOutcome {
        match node.node_type.as_str() {
            "trigger" => NodeOutcome::ok("output_1", None),
            "condition" => {
                let expression = cfg_str(&node.config, "expression").unwrap_or_default();
                let order = self.db.get_order(&ctx.order_id).ok().flatten();
                let result = eval_condition_expression(&expression, order.as_ref());
                let output = if result { "output_1" } else { "output_2" };
                NodeOutcome::ok(
                    output,
                    Some(json!({ "expression": expression, "result": result })),
                )
            }
            "delay" => {
                let mode = cfg_str(&node.config, "delayMode").unwrap_or_else(|| "fixed".into());
                let delay_ms: i64 = if mode == "random" {
                    let min = cfg_i64(&node.config, "delayMinMs", 0).max(0);
                    let max = cfg_i64(&node.config, "delayMaxMs", 10_000).max(min);
                    use rand::Rng;
                    rand::thread_rng().gen_range(min..=max)
                } else {
                    let ms = cfg_i64(&node.config, "delayMs", 0);
                    if ms > 0 {
                        ms
                    } else {
                        cfg_i64(&node.config, "delaySeconds", 0) * 1000
                    }
                };
                if delay_ms > 0 {
                    tokio::time::sleep(std::time::Duration::from_millis(delay_ms as u64)).await;
                }
                NodeOutcome::ok("output_1", Some(json!({ "delayMs": delay_ms })))
            }
            "notify" => {
                let message = cfg_str(&node.config, "message").unwrap_or_default();
                if message.trim().is_empty() {
                    return NodeOutcome::ok("output_1", None);
                }
                let (Some(chat_id), Some(buyer_id)) =
                    (ctx.chat_id.as_deref(), ctx.buyer_user_id.as_deref())
                else {
                    tracing::warn!("通知节点缺少 chatId 或 buyerUserId: {}", ctx.order_id);
                    return NodeOutcome::ok("output_1", None);
                };
                if !self
                    .manager
                    .send_message(&ctx.account_id, chat_id, buyer_id, &message)
                {
                    return NodeOutcome::fail("发送通知消息失败");
                }
                let _ = self.store_outgoing(&ctx.account_id, chat_id, &message, "outbound");
                NodeOutcome::ok("output_1", None)
            }
            "delivery" => {
                let rule = match self.db.get_autosell_rule(ctx.rule_id) {
                    Ok(Some(r)) => r,
                    Ok(None) => return NodeOutcome::fail("发货规则不存在"),
                    Err(e) => return NodeOutcome::fail(e.to_string()),
                };
                let result = match self
                    .process_auto_sell(
                        &ctx.account_id,
                        &ctx.order_id,
                        ctx.item_id.as_deref(),
                        &rule.trigger_on,
                    )
                    .await
                {
                    Ok(r) => r,
                    Err(e) => return NodeOutcome::fail(e.to_string()),
                };
                if !result.success {
                    return NodeOutcome::fail(
                        result.error.unwrap_or_else(|| "自动发货失败".into()),
                    );
                }
                if let Some(content) = result.content {
                    if let (Some(chat_id), Some(buyer_id)) =
                        (ctx.chat_id.as_deref(), ctx.buyer_user_id.as_deref())
                    {
                        if !self
                            .manager
                            .send_message(&ctx.account_id, chat_id, buyer_id, &content)
                        {
                            return NodeOutcome::fail("发送发货消息失败");
                        }
                        let _ = self.store_outgoing(&ctx.account_id, chat_id, &content, "outbound");
                    } else {
                        tracing::warn!("发货节点缺少 chatId，无法发送消息: {}", ctx.order_id);
                    }
                }
                NodeOutcome::ok("output_1", Some(json!({ "rule": rule.name })))
            }
            "ship" => {
                let mode =
                    cfg_str(&node.config, "deliveryMode").unwrap_or_else(|| "virtual".into());
                let res = if mode == "freeshipping" {
                    match (ctx.item_id.as_deref(), ctx.buyer_user_id.as_deref()) {
                        (Some(item_id), Some(buyer_id)) => {
                            gcbot_goofish::mtops::free_shipping(
                                &self.http,
                                self.backend.as_ref(),
                                &ctx.account_id,
                                &ctx.order_id,
                                item_id,
                                buyer_id,
                            )
                            .await
                        }
                        _ => {
                            gcbot_goofish::mtops::confirm_shipment(
                                &self.http,
                                self.backend.as_ref(),
                                &ctx.account_id,
                                &ctx.order_id,
                            )
                            .await
                        }
                    }
                } else {
                    gcbot_goofish::mtops::confirm_shipment(
                        &self.http,
                        self.backend.as_ref(),
                        &ctx.account_id,
                        &ctx.order_id,
                    )
                    .await
                };
                match res {
                    Ok(()) => NodeOutcome::ok("output_1", None),
                    Err(e) => NodeOutcome::fail(e),
                }
            }
            "autoreply" => {
                let prompt = cfg_str(&node.config, "promptMessage").unwrap_or_default();
                if !prompt.trim().is_empty() {
                    if let (Some(chat_id), Some(buyer_id)) =
                        (ctx.chat_id.as_deref(), ctx.buyer_user_id.as_deref())
                    {
                        if self
                            .manager
                            .send_message(&ctx.account_id, chat_id, buyer_id, &prompt)
                        {
                            let _ =
                                self.store_outgoing(&ctx.account_id, chat_id, &prompt, "outbound");
                        } else {
                            tracing::warn!("发送等待回复提示消息失败: {}", ctx.order_id);
                        }
                    }
                }
                let keywords = keyword_list_from_value(node.config.get("keywords"))
                    .or_else(|| keyword_list_from_value(node.config.get("expectedKeywords")))
                    .unwrap_or_else(default_keywords);
                NodeOutcome {
                    status: "waiting",
                    output: None,
                    detail: Some(json!({ "keywords": keywords })),
                    error: None,
                    waiting: true,
                    expected_keywords: Some(keywords),
                }
            }
            other => NodeOutcome::fail(format!("未知节点类型: {other}")),
        }
    }

    pub async fn handle_user_reply(
        &self,
        account_id: &str,
        chat_id: &str,
        buyer_user_id: &str,
        message: &str,
    ) -> AppResult<bool> {
        let waiting = self.db.list_waiting_executions(account_id)?;
        for execution in waiting {
            if let Some(ctx_chat) = execution
                .context
                .get("chatId")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
            {
                if ctx_chat != chat_id {
                    continue;
                }
            }
            let keywords = execution
                .expected_keywords
                .clone()
                .unwrap_or_else(default_keywords);
            let lower = message.to_lowercase();
            let matched = keywords
                .iter()
                .any(|kw| !kw.is_empty() && lower.contains(&kw.to_lowercase()));
            if !matched {
                continue;
            }
            let Some(snapshot) = execution.workflow_snapshot.clone() else {
                continue;
            };
            let Some(current_node) = execution.current_node_id.clone() else {
                continue;
            };
            let next = find_next_node(&snapshot, &current_node, "output_1");
            let now = now_ms();
            self.db.update_execution(
                execution.id,
                &ExecutionUpdate {
                    status: "running",
                    current_node_id: Some(&current_node),
                    waiting_for_reply: false,
                    expected_keywords: None,
                    last_error: None,
                    finished: false,
                    now,
                },
            )?;
            match next {
                Some(node_id) => {
                    let mut ctx: WorkflowContext = serde_json::from_value(
                        execution.context.clone(),
                    )
                    .unwrap_or(WorkflowContext {
                        order_id: execution.order_id.clone(),
                        account_id: execution.account_id.clone(),
                        item_id: None,
                        rule_id: execution.rule_id.unwrap_or(0),
                        buyer_user_id: Some(buyer_user_id.to_string()),
                        chat_id: Some(chat_id.to_string()),
                    });
                    if ctx.chat_id.is_none() {
                        ctx.chat_id = Some(chat_id.to_string());
                    }
                    if ctx.buyer_user_id.is_none() {
                        ctx.buyer_user_id = Some(buyer_user_id.to_string());
                    }
                    self.execute_from_node(execution.id, &snapshot, &node_id, ctx)
                        .await?;
                }
                None => {
                    self.db.update_execution(
                        execution.id,
                        &ExecutionUpdate {
                            status: "completed",
                            current_node_id: Some(&current_node),
                            waiting_for_reply: false,
                            expected_keywords: None,
                            last_error: None,
                            finished: true,
                            now,
                        },
                    )?;
                    self.emit(
                        "workflow.execution",
                        json!({ "executionId": execution.id, "status": "completed" }),
                    );
                }
            }
            return Ok(true);
        }
        Ok(false)
    }

    pub fn get_execution_with_steps(
        &self,
        execution_id: i64,
    ) -> AppResult<(gcbot_core::models::WorkflowExecution, Vec<WorkflowStep>)> {
        let execution = self
            .db
            .get_execution(execution_id)?
            .ok_or_else(|| AppError::NotFound("执行记录不存在".into()))?;
        let steps = self.db.list_steps(execution_id)?;
        Ok((execution, steps))
    }
}
