use std::sync::Arc;

use gcbot_automation::{AppServices, WorkflowContext};
use gcbot_core::models::WorkflowDefinition;
use gcbot_storage::Db;
use serde_json::json;

fn definition() -> WorkflowDefinition {
    serde_json::from_value(json!({
        "schemaVersion": 1,
        "nodes": [
            { "id": "trigger", "type": "trigger", "name": "触发", "config": {}, "x": 0, "y": 0 },
            { "id": "cond", "type": "condition", "name": "条件判断", "config": { "expression": "order.price > 100" }, "x": 280, "y": 0 },
            { "id": "notify", "type": "notify", "name": "通知", "config": { "message": "hello" }, "x": 560, "y": 0 }
        ],
        "edges": [
            { "id": "e1", "from": "trigger", "fromPort": "output_1", "to": "cond", "toPort": "input_1" },
            { "id": "e2", "from": "cond", "fromPort": "output_2", "to": "notify", "toPort": "input_1" }
        ]
    }))
    .unwrap()
}

#[tokio::test]
async fn workflow_runs_condition_false_branch_and_records_steps() {
    let db = Db::open(":memory:").unwrap();
    let services = AppServices::new(db.clone(), [7u8; 32]);
    let workflow = db
        .create_workflow("测试流程", "", &definition(), false, 1)
        .unwrap();

    let exec_id = services
        .start_workflow_execution(
            Some(workflow.id),
            WorkflowContext {
                order_id: "order-1".into(),
                account_id: "acc-1".into(),
                item_id: None,
                rule_id: 999,
                buyer_user_id: None,
                chat_id: None,
            },
        )
        .await
        .unwrap();

    let (execution, steps) = services.get_execution_with_steps(exec_id).unwrap();
    assert_eq!(execution.status, "completed");
    assert_eq!(steps.len(), 3);
    assert_eq!(steps[0].node_id, "trigger");
    assert_eq!(steps[1].node_id, "cond");
    assert_eq!(steps[1].output_path.as_deref(), Some("output_2"));
    assert_eq!(steps[2].node_id, "notify");
    assert_eq!(steps[2].status, "success");
}

#[tokio::test]
async fn waiting_node_can_resume_on_user_reply() {
    let db = Db::open(":memory:").unwrap();
    let services = AppServices::new(db.clone(), [9u8; 32]);
    let def: WorkflowDefinition = serde_json::from_value(json!({
        "schemaVersion": 1,
        "nodes": [
            { "id": "trigger", "type": "trigger", "name": "触发", "config": {}, "x": 0, "y": 0 },
            { "id": "wait", "type": "autoreply", "name": "等待回复", "config": { "promptMessage": "请确认", "keywords": ["确认"] }, "x": 280, "y": 0 },
            { "id": "delay", "type": "delay", "name": "延迟", "config": { "delayMs": 0 }, "x": 560, "y": 0 }
        ],
        "edges": [
            { "id": "e1", "from": "trigger", "fromPort": "output_1", "to": "wait", "toPort": "input_1" },
            { "id": "e2", "from": "wait", "fromPort": "output_1", "to": "delay", "toPort": "input_1" }
        ]
    }))
    .unwrap();
    let workflow = db.create_workflow("等待流程", "", &def, false, 1).unwrap();
    let exec_id = services
        .start_workflow_execution(
            Some(workflow.id),
            WorkflowContext {
                order_id: "order-2".into(),
                account_id: "acc-1".into(),
                item_id: None,
                rule_id: 1,
                buyer_user_id: Some("buyer-1".into()),
                chat_id: Some("chat-1".into()),
            },
        )
        .await
        .unwrap();

    let (execution, _) = services.get_execution_with_steps(exec_id).unwrap();
    assert_eq!(execution.status, "waiting");
    assert!(execution.waiting_for_reply);

    let handled = services
        .handle_user_reply("acc-1", "chat-1", "buyer-1", "好的，确认")
        .await
        .unwrap();
    assert!(handled);
    let (execution, steps) = services.get_execution_with_steps(exec_id).unwrap();
    // 注意：notify 节点缺连接账号时仍会继续执行并完成
    assert_eq!(execution.status, "completed");
    assert!(steps
        .iter()
        .any(|s| s.node_id == "wait" && s.status == "waiting"));
    assert!(steps
        .iter()
        .any(|s| s.node_id == "delay" && s.status == "success"));
}
