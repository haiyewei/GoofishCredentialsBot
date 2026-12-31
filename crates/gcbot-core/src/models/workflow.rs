use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowNode {
    pub id: String,
    #[serde(rename = "type")]
    pub node_type: String,
    pub name: String,
    #[serde(default)]
    pub config: Value,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowEdge {
    pub id: String,
    pub from: String,
    #[serde(default = "default_port")]
    pub from_port: String,
    pub to: String,
    #[serde(default = "default_input")]
    pub to_port: String,
}

fn default_port() -> String {
    "output_1".into()
}

fn default_input() -> String {
    "input_1".into()
}

fn default_schema_version() -> i32 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowDefinition {
    #[serde(default = "default_schema_version")]
    pub schema_version: i32,
    #[serde(default)]
    pub nodes: Vec<WorkflowNode>,
    #[serde(default)]
    pub edges: Vec<WorkflowEdge>,
}

impl Default for WorkflowDefinition {
    fn default() -> Self {
        Self {
            schema_version: 1,
            nodes: Vec::new(),
            edges: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Workflow {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub definition: WorkflowDefinition,
    pub is_default: bool,
    pub enabled: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowExecution {
    pub id: i64,
    pub workflow_id: Option<i64>,
    pub workflow_snapshot: Option<WorkflowDefinition>,
    pub account_id: String,
    pub order_id: String,
    pub rule_id: Option<i64>,
    pub status: String,
    pub current_node_id: Option<String>,
    pub waiting_for_reply: bool,
    pub expected_keywords: Option<Vec<String>>,
    pub context: Value,
    pub last_error: Option<String>,
    pub started_at: Option<i64>,
    pub finished_at: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowStep {
    pub id: i64,
    pub execution_id: i64,
    pub seq: i64,
    pub node_id: String,
    pub node_type: String,
    pub status: String,
    pub output_path: Option<String>,
    pub detail: Option<Value>,
    pub error_message: Option<String>,
    pub started_at: Option<i64>,
    pub finished_at: Option<i64>,
}

pub fn default_workflow_definition() -> WorkflowDefinition {
    WorkflowDefinition {
        schema_version: 1,
        nodes: vec![
            WorkflowNode {
                id: "trigger".into(),
                node_type: "trigger".into(),
                name: "触发".into(),
                config: json!({}),
                x: 80.0,
                y: 200.0,
            },
            WorkflowNode {
                id: "delivery_1".into(),
                node_type: "delivery".into(),
                name: "发货".into(),
                config: json!({}),
                x: 360.0,
                y: 200.0,
            },
            WorkflowNode {
                id: "ship_1".into(),
                node_type: "ship".into(),
                name: "标记发货".into(),
                config: json!({ "deliveryMode": "virtual" }),
                x: 640.0,
                y: 200.0,
            },
        ],
        edges: vec![
            WorkflowEdge {
                id: "e1".into(),
                from: "trigger".into(),
                from_port: "output_1".into(),
                to: "delivery_1".into(),
                to_port: "input_1".into(),
            },
            WorkflowEdge {
                id: "e2".into(),
                from: "delivery_1".into(),
                from_port: "output_1".into(),
                to: "ship_1".into(),
                to_port: "input_1".into(),
            },
        ],
    }
}
