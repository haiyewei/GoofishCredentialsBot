use gcbot_core::models::Order;
use serde_json::Value;

/// 受限条件表达式求值：支持比较运算与 .includes("...")
pub fn eval_condition_expression(expression: &str, order: Option<&Order>) -> bool {
    let expr = expression.trim();
    if expr.is_empty() {
        return false;
    }

    // includes 形式：order.goodsName.includes("xxx")
    if let Some(idx) = expr.find(".includes(") {
        let field = expr[..idx].trim();
        let inner = expr[idx + ".includes(".len()..]
            .trim_end_matches(')')
            .trim();
        let needle = inner.trim_matches(|c| c == '\'' || c == '"');
        let haystack = string_field(order, field);
        return haystack
            .map(|h| h.to_lowercase().contains(&needle.to_lowercase()))
            .unwrap_or(false);
    }

    // 比较运算
    let ops = [">=", "<=", "==", "!=", ">", "<"];
    for op in ops {
        if let Some(idx) = expr.find(op) {
            let field = expr[..idx].trim();
            let rhs = expr[idx + op.len()..].trim();
            let quoted = rhs.starts_with('"') || rhs.starts_with('\'');
            let rhs_str = rhs.trim_matches(|c| c == '\'' || c == '"');
            if quoted {
                let Some(lhs) = string_field(order, field) else {
                    return false;
                };
                return match op {
                    "==" => lhs == rhs_str,
                    "!=" => lhs != rhs_str,
                    _ => false,
                };
            }
            let (Some(lhs), Ok(rhs_num)) = (numeric_field(order, field), rhs_str.parse::<f64>())
            else {
                return false;
            };
            return match op {
                ">=" => lhs >= rhs_num,
                "<=" => lhs <= rhs_num,
                ">" => lhs > rhs_num,
                "<" => lhs < rhs_num,
                "==" => (lhs - rhs_num).abs() < f64::EPSILON,
                "!=" => (lhs - rhs_num).abs() > f64::EPSILON,
                _ => false,
            };
        }
    }

    // 布尔字段：order.xxx
    if expr.starts_with("order.") {
        return numeric_field(order, expr)
            .map(|n| n != 0.0)
            .unwrap_or(false);
    }
    false
}

fn string_field(order: Option<&Order>, field: &str) -> Option<String> {
    let order = order?;
    match field {
        "order.goodsName" => order.item_title.clone(),
        "order.goodsId" => order.item_id.clone(),
        "order.buyerNick" => order
            .buyer_nickname
            .clone()
            .or_else(|| order.buyer_id.clone()),
        "order.buyerId" => order.buyer_id.clone(),
        "order.status" => Some(order.status_key.clone()),
        "order.statusText" => Some(order.status_key.clone()).or(order.status_text.clone()),
        "order.orderId" => Some(order.order_id.clone()),
        "order.buyerMessage" => Some(String::new()),
        _ => None,
    }
}

fn numeric_field(order: Option<&Order>, field: &str) -> Option<f64> {
    let order = order?;
    match field {
        "order.price" => order.price_cents.map(|c| c as f64 / 100.0),
        "order.priceCents" => order.price_cents.map(|c| c as f64),
        "order.quantity" => Some(order.quantity as f64),
        "order.status" => Some(match order.status_key.as_str() {
            "pending_payment" => 1.0,
            "pending_receipt" => 2.0,
            "completed" => 3.0,
            _ => 0.0,
        }),
        _ => None,
    }
}

/// 从节点 config Value 中读取字段的小工具
pub fn cfg_str(config: &Value, key: &str) -> Option<String> {
    config
        .get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}

pub fn cfg_i64(config: &Value, key: &str, default: i64) -> i64 {
    config
        .get(key)
        .and_then(|v| v.as_i64().or_else(|| v.as_f64().map(|f| f as i64)))
        .unwrap_or(default)
}

pub fn cfg_bool(config: &Value, key: &str) -> bool {
    config.get(key).and_then(|v| v.as_bool()).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_order() -> Order {
        Order {
            order_id: "o1".into(),
            account_id: "a1".into(),
            conversation_id: None,
            chat_id: None,
            item_id: Some("item-1".into()),
            item_title: Some("游戏点卡".into()),
            item_image_url: None,
            price_cents: Some(12_800),
            currency: "CNY".into(),
            quantity: 2,
            buyer_id: Some("b1".into()),
            buyer_nickname: Some("小明".into()),
            platform_status: Some(2),
            status_key: "pending_shipment".into(),
            status_text: Some("待发货".into()),
            order_at: None,
            pay_at: None,
            ship_at: None,
            complete_at: None,
            created_at: 0,
            updated_at: 0,
        }
    }

    #[test]
    fn numeric_conditions() {
        let o = sample_order();
        assert!(eval_condition_expression("order.price > 100", Some(&o)));
        assert!(!eval_condition_expression("order.price > 200", Some(&o)));
        assert!(eval_condition_expression("order.quantity == 2", Some(&o)));
    }

    #[test]
    fn string_conditions() {
        let o = sample_order();
        assert!(eval_condition_expression(
            "order.goodsName.includes(\"点卡\")",
            Some(&o)
        ));
        assert!(!eval_condition_expression(
            "order.goodsName.includes(\"衣服\")",
            Some(&o)
        ));
        assert!(eval_condition_expression(
            "order.goodsId == \"item-1\"",
            Some(&o)
        ));
        assert!(eval_condition_expression(
            "order.buyerNick == \"小明\"",
            Some(&o)
        ));
    }

    #[test]
    fn invalid_conditions_are_false() {
        assert!(!eval_condition_expression("", None));
        assert!(!eval_condition_expression("unknown expression", None));
    }
}
