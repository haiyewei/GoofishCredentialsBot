use gcbot_ai::ToolExecutor;
use gcbot_storage::Db;
use serde_json::{json, Value};

/// AI 工具：查询当前对话买家在本店的订单
pub struct ContextToolExecutor {
    pub db: Db,
    pub account_id: String,
    pub buyer_user_id: String,
}

impl ToolExecutor for ContextToolExecutor {
    fn execute(&self, name: &str, _arguments: &str) -> Result<String, String> {
        match name {
            "query_buyer_orders" => {
                let orders = self
                    .db
                    .list_orders(Some(&self.account_id), None, 50, 0)
                    .map_err(|e| e.to_string())?;
                let matched: Vec<Value> = orders
                    .into_iter()
                    .filter(|o| o.buyer_id.as_deref() == Some(self.buyer_user_id.as_str()))
                    .take(10)
                    .map(|o| {
                        json!({
                            "orderId": o.order_id,
                            "itemTitle": o.item_title,
                            "price": o.price_cents.map(|c| format!("{:.2}", c as f64 / 100.0)),
                            "status": o.status_text.unwrap_or(o.status_key),
                            "orderTime": o.order_at,
                            "payTime": o.pay_at,
                            "shipTime": o.ship_at
                        })
                    })
                    .collect();
                if matched.is_empty() {
                    Ok(
                        json!({ "success": true, "orders": [], "message": "该买家暂无订单记录" })
                            .to_string(),
                    )
                } else {
                    Ok(json!({ "success": true, "orders": matched }).to_string())
                }
            }
            _ => Ok(json!({ "success": false, "message": "未知工具" }).to_string()),
        }
    }
}
