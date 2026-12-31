use gcbot_ai::{AiConfig, AiMessage};
use gcbot_core::error::AppResult;
use gcbot_core::events::ChatMessage;
use gcbot_core::models::AutoReplyRule;
use regex::Regex;

use crate::ai_tools::ContextToolExecutor;
use crate::services::AppServices;

impl AppServices {
    fn match_rule_content(rule: &AutoReplyRule, content: &str) -> bool {
        let pattern = rule.match_pattern.trim();
        let text = content.trim();
        match rule.match_type.as_str() {
            "exact" => text == pattern,
            "contains" => !pattern.is_empty() && text.contains(pattern),
            "regex" => Regex::new(pattern)
                .map(|re| {
                    Regex::new(&format!("(?i){pattern}"))
                        .unwrap_or(re)
                        .is_match(text)
                })
                .unwrap_or(false),
            "ai" => {
                if pattern.is_empty() || pattern == "*" {
                    return true;
                }
                let lower = text.to_lowercase();
                pattern
                    .split(',')
                    .map(|k| k.trim().to_lowercase())
                    .filter(|k| !k.is_empty())
                    .any(|kw| lower.contains(&kw))
            }
            _ => false,
        }
    }

    fn match_rule(rule: &AutoReplyRule, content: &str) -> bool {
        match rule.match_type.as_str() {
            "exact" => content.trim() == rule.match_pattern.trim(),
            "contains" => !rule.match_pattern.is_empty() && content.contains(&rule.match_pattern),
            "regex" => Regex::new(&rule.match_pattern)
                .map(|re| re.is_match(content))
                .unwrap_or(false),
            "ai" => Self::match_rule_content(rule, content),
            _ => false,
        }
    }

    pub async fn check_auto_reply(
        &self,
        msg: &ChatMessage,
        conversation_id: i64,
    ) -> AppResult<Option<String>> {
        let rules = self.db.list_autoreply_rules(Some(&msg.account_id))?;
        let normal: Vec<&AutoReplyRule> = rules
            .iter()
            .filter(|r| r.enabled && !r.exclude_match)
            .collect();
        let excludes: Vec<&AutoReplyRule> = rules
            .iter()
            .filter(|r| r.enabled && r.exclude_match)
            .collect();

        for rule in normal {
            if rule.match_type == "ai" {
                if Self::match_rule(rule, &msg.content) {
                    if let Some(reply) = self
                        .generate_ai_reply(msg, conversation_id, rule.reply_content.as_deref())
                        .await
                    {
                        return Ok(Some(reply));
                    }
                }
                continue;
            }
            if Self::match_rule(rule, &msg.content) {
                if let Some(content) = rule.reply_content.clone().filter(|s| !s.trim().is_empty()) {
                    tracing::info!("[{}] 消息匹配规则 \"{}\"", msg.account_id, rule.name);
                    return Ok(Some(content));
                }
            }
        }

        // 兜底规则（exclude_match=true 视为未命中普通规则后的兜底回复）
        for rule in excludes {
            if rule.match_type == "ai" {
                if let Some(reply) = self
                    .generate_ai_reply(msg, conversation_id, rule.reply_content.as_deref())
                    .await
                {
                    return Ok(Some(reply));
                }
                continue;
            }
            if let Some(content) = rule.reply_content.clone().filter(|s| !s.trim().is_empty()) {
                return Ok(Some(content));
            }
        }
        Ok(None)
    }

    async fn generate_ai_reply(
        &self,
        msg: &ChatMessage,
        conversation_id: i64,
        rule_prompt: Option<&str>,
    ) -> Option<String> {
        let mut cfg = match self.load_ai_config() {
            Ok(c) => c,
            Err(e) => {
                tracing::warn!("load ai config failed: {e}");
                return None;
            }
        };
        if !cfg.enabled || cfg.api_key.is_empty() {
            tracing::warn!("AI 服务未配置或未启用");
            return None;
        }
        if cfg.model.is_empty() {
            cfg.model = "gpt-4o-mini".into();
        }
        let system_prompt = rule_prompt
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.to_string())
            .or_else(|| {
                if cfg.system_prompt.trim().is_empty() {
                    None
                } else {
                    Some(cfg.system_prompt.clone())
                }
            })
            .unwrap_or_else(|| {
                "你是一个闲鱼卖家的智能客服助手，请用简洁友好的语气回复买家的消息。".into()
            });

        let mut messages: Vec<AiMessage> = vec![AiMessage::system(format!(
            "{system_prompt}\n\n你可以使用 query_buyer_orders 工具查询当前买家在本店的订单信息。"
        ))];
        messages.push(AiMessage::system(format!(
            "当前对话信息：买家昵称: {}；",
            msg.sender_name
        )));

        if let Ok(history) = self.db.list_messages(conversation_id, 10, None) {
            for m in history {
                let role = if m.direction == "in" {
                    "user"
                } else {
                    "assistant"
                };
                messages.push(AiMessage {
                    role: role.into(),
                    content: m.content,
                    tool_call_id: None,
                    tool_calls: None,
                });
            }
        }
        messages.push(AiMessage::user(msg.content.clone()));

        let executor = ContextToolExecutor {
            db: self.db.clone(),
            account_id: msg.account_id.clone(),
            buyer_user_id: msg.sender_id.clone(),
        };
        let cfg = AiConfig {
            enabled: true,
            ..cfg
        };
        match gcbot_ai::generate_reply(&self.http, &cfg, messages, Some(&executor)).await {
            Ok(reply) => reply,
            Err(e) => {
                tracing::warn!("AI 回复失败: {e}");
                None
            }
        }
    }
}
