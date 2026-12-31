use reqwest::Client;
use serde_json::{json, Value};

#[derive(Debug, Clone)]
pub struct AiConfig {
    pub enabled: bool,
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub system_prompt: String,
}

#[derive(Debug, Clone)]
pub struct AiMessage {
    pub role: String,
    pub content: String,
    pub tool_call_id: Option<String>,
    pub tool_calls: Option<Value>,
}

impl AiMessage {
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: "system".into(),
            content: content.into(),
            tool_call_id: None,
            tool_calls: None,
        }
    }
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".into(),
            content: content.into(),
            tool_call_id: None,
            tool_calls: None,
        }
    }
    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: "assistant".into(),
            content: content.into(),
            tool_call_id: None,
            tool_calls: None,
        }
    }
    pub fn to_value(&self) -> Value {
        let mut obj = serde_json::Map::new();
        obj.insert("role".into(), Value::String(self.role.clone()));
        obj.insert("content".into(), Value::String(self.content.clone()));
        if let Some(id) = &self.tool_call_id {
            obj.insert("tool_call_id".into(), Value::String(id.clone()));
        }
        if let Some(tc) = &self.tool_calls {
            obj.insert("tool_calls".into(), tc.clone());
        }
        Value::Object(obj)
    }
}

pub trait ToolExecutor: Send + Sync {
    fn execute(&self, name: &str, arguments: &str) -> Result<String, String>;
}

pub fn default_tools() -> Vec<Value> {
    vec![json!({
        "type": "function",
        "function": {
            "name": "query_buyer_orders",
            "description": "查询当前买家在本店的最近 10 条订单信息，用于回答订单相关问题",
            "parameters": {
                "type": "object",
                "properties": {},
                "required": []
            }
        }
    })]
}

fn chat_url(base_url: &str) -> String {
    let base = base_url.trim_end_matches('/');
    if base.ends_with("/chat/completions") {
        base.to_string()
    } else {
        format!("{base}/chat/completions")
    }
}

async fn call_chat(
    http: &Client,
    cfg: &AiConfig,
    messages: &[AiMessage],
    tools: Option<&[Value]>,
    max_tokens: u32,
    temperature: f32,
) -> Result<Value, String> {
    let mut body = json!({
        "model": if cfg.model.is_empty() { "gpt-3.5-turbo" } else { &cfg.model },
        "messages": messages.iter().map(|m| m.to_value()).collect::<Vec<_>>(),
        "max_tokens": max_tokens,
        "temperature": temperature
    });
    if let Some(tools) = tools {
        if !tools.is_empty() {
            body["tools"] = Value::Array(tools.to_vec());
            body["tool_choice"] = Value::String("auto".into());
        }
    }
    let res = http
        .post(chat_url(&cfg.base_url))
        .bearer_auth(&cfg.api_key)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("AI 请求失败: {e}"))?;
    let status = res.status();
    let text = res.text().await.map_err(|e| e.to_string())?;
    if !status.is_success() {
        return Err(format!(
            "AI 接口错误 {status}: {}",
            text.chars().take(300).collect::<String>()
        ));
    }
    serde_json::from_str::<Value>(&text).map_err(|e| format!("AI 响应解析失败: {e}"))
}

/// 调用 AI 生成回复；支持一轮/多轮 tool calling。
pub async fn generate_reply(
    http: &Client,
    cfg: &AiConfig,
    mut messages: Vec<AiMessage>,
    executor: Option<&dyn ToolExecutor>,
) -> Result<Option<String>, String> {
    if !cfg.enabled || cfg.api_key.is_empty() {
        return Ok(None);
    }
    let tools = if executor.is_some() {
        Some(default_tools())
    } else {
        None
    };

    let mut last_value = call_chat(http, cfg, &messages, tools.as_deref(), 500, 0.7).await?;

    for _round in 0..3 {
        let message = last_value
            .pointer("/choices/0/message")
            .cloned()
            .unwrap_or(Value::Null);
        let tool_calls = message
            .get("tool_calls")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        if tool_calls.is_empty() {
            let content = message
                .get("content")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            return Ok(content);
        }

        let assistant_content = message
            .get("content")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        messages.push(AiMessage {
            role: "assistant".into(),
            content: assistant_content,
            tool_call_id: None,
            tool_calls: Some(Value::Array(tool_calls.clone())),
        });

        for tc in &tool_calls {
            let call_id = tc
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let name = tc
                .pointer("/function/name")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let args = tc
                .pointer("/function/arguments")
                .and_then(|v| v.as_str())
                .unwrap_or("{}");
            let result = match executor {
                Some(ex) => ex
                    .execute(name, args)
                    .unwrap_or_else(|e| json!({"success": false, "message": e}).to_string()),
                None => json!({"success": false, "message": "unknown tool"}).to_string(),
            };
            messages.push(AiMessage {
                role: "tool".into(),
                content: result,
                tool_call_id: Some(call_id),
                tool_calls: None,
            });
        }

        last_value = call_chat(http, cfg, &messages, None, 500, 0.7).await?;
    }

    Ok(last_value
        .pointer("/choices/0/message/content")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty()))
}

pub async fn test_connection(http: &Client, cfg: &AiConfig) -> Result<(), String> {
    if cfg.api_key.is_empty() {
        return Err("AI 服务未配置，请先设置 API Key".into());
    }
    let messages = vec![AiMessage::user("你好")];
    let value = call_chat(http, cfg, &messages, None, 10, 0.2).await?;
    if value
        .pointer("/choices/0/message/content")
        .and_then(|v| v.as_str())
        .map(|s| !s.is_empty())
        .unwrap_or(false)
    {
        Ok(())
    } else {
        Err("未收到有效响应".into())
    }
}
