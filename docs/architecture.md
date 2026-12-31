# 架构与开发说明

## Workspace 依赖方向

```
core ◄── storage
  ▲       ▲
  │       │
goofish  ai   observability
  ▲       ▲       ▲
  └──── automation ────┐
          ▲            │
         api ──────────┘
          ▲
        gcbot-app
```

- `core`：纯领域模型（serde camelCase）、错误、事件、AES-256-GCM / Argon2 / Session token 工具。
- `storage`：`Db`（`Arc<Mutex<rusqlite::Connection>>`，WAL + 外键 + busy_timeout），`migrate.rs` 通过 `include_str!` 内嵌 `migrations/*.sql`，`repos/*` 提供函数式仓库方法，`methods.rs` 将其暴露为 `Db` 方法。
- `goofish`：协议独立 crate，通过 `GoofishBackend` trait 读写 Cookie 与账号状态，不依赖 storage；`ClientManager` 管理每账号 tokio 任务、心跳 15s、Token 每小时刷新、断线 5 次重连。
- `ai`：`reqwest` 调用 OpenAI 兼容 `/chat/completions`，支持多轮 tool calling；`ToolExecutor` trait 由 `automation` 实现（`query_buyer_orders`）。
- `observability`：tracing 文件日志（`logs/app.log.YYYY-MM-DD`），日志读取与脱敏。
- `automation`：`AppServices` 门面，负责账号、消息流水线、订单同步、规则匹配、自动发货、工作流状态机、设置与仪表盘统计。
- `api`：axum 路由、DTO、`ApiError`、Session 鉴权提取器、CSRF 中间件、登录限流、`/ws` 广播、`rust-embed` 嵌入 `frontend/dist`。
- `gcbot-app`（产物名 `gcbot`）：配置加载、bootstrap（默认设置 + 默认工作流）、装配、优雅退出。

## 数据流

1. 账号 Cookie 经 AES-256-GCM 加密存 `account_credentials`；`ClientManager` 连接闲鱼 WS。
2. 收到同步消息 → `parser` 解密提取 → `IncomingMessage` channel → `automation` 消息流水线：
   - 写入 `conversations`/`messages`，更新未读与预览，推送 `conversation.message`；
   - 订单状态消息：异步拉取 MTOP 订单详情，更新 `orders`，状态变化触发自动发货规则 → 启动工作流；
   - 普通消息：先恢复等待中的工作流（关键词匹配），否则匹配自动回复规则（含 AI）。
3. 自动发货规则支持固定内容 / 库存消费（事务）/ API 取货（`{{orderId}}` 等变量替换 + `responseField`），记录 `delivery_logs`。
4. 工作流：执行快照存入 `workflow_executions`，循环执行节点并写 `workflow_steps`；`autoreply` 节点挂起为 `waiting`，买家回复匹配关键词后从当前节点继续。

## 数据库表（19 张）

- `users`、`sessions`、`settings`、`secrets`、`audit_logs`
- `accounts`、`account_credentials`、`account_status`
- `conversations`、`messages`、`user_avatars`
- `orders`
- `autoreply_rules`、`autosell_rules`、`stock_items`、`delivery_logs`
- `workflows`、`workflow_executions`、`workflow_steps`

约束要点：
- 时间统一 Unix 毫秒（UTC）；布尔 0/1 + CHECK。
- `workflows(is_default)` 部分唯一索引保证最多一个默认流程。
- `workflow_executions(order_id)` 部分唯一索引保证同一订单只有一个活跃执行。
- `messages(conversation_id, msg_id)` 部分唯一索引用于消息去重。
- `workflow_executions.workflow_snapshot_json` 保存启动时流程定义，避免后续编辑影响历史执行。

## 工作流节点

| 类型 | 配置字段 | 行为 / 出口 |
|---|---|---|
| `trigger` | - | 入口，`output_1` |
| `condition` | `expression` | 受限表达式求值，`output_1` 成立 / `output_2` 不成立 |
| `delay` | `delayMode`、`delayMs` 或 `delayMinMs`/`delayMaxMs` | 固定或随机延迟，`output_1` |
| `notify` | `message` | 发送消息给买家，`output_1` |
| `delivery` | - | 执行绑定规则自动发货并发送内容，`output_1` |
| `ship` | `deliveryMode` = `virtual` / `freeshipping` | 调用 MTOP 发货接口，`output_1` |
| `autoreply` | `promptMessage`、`keywords`、`matchMode` | 发送提示并进入 `waiting`，回复命中后走 `output_1` |

条件表达式示例：`order.price > 100`、`order.goodsName.includes("点卡")`、`order.status == "pending_shipment"`。

## 安全

- 首次访问 `/api/v1/auth/status` 返回 `needsSetup`，通过 `/auth/setup` 创建管理员（Argon2id）。
- 登录失败 5 次锁定 5 分钟（内存限流）；Session token 仅以 SHA-256 存库；Cookie 属性 `HttpOnly; SameSite=Strict`。
- 写请求 CSRF 校验：要求 `X-Requested-With: XMLHttpRequest` 或同源 `Origin`。
- `/ws` 连接需已登录 Session。
- Cookie 与 AI API Key 使用 AES-256-GCM 加密（主密钥来自 `APP_SECRET_KEY` 或自动生成的 `data/master.key`）。
- `audit_logs` 记录 setup/login/settings 修改等关键操作；日志脱敏工具位于 `gcbot-observability`。

## 测试

- `crates/gcbot-goofish`：签名、Cookie 合并、MessagePack、消息提取与过滤单测。
- `crates/gcbot-automation`：条件表达式单测；`tests/workflow_engine.rs` 覆盖条件分支、步骤记录、等待回复恢复。
- `crates/gcbot-api`：`tests/api_flow.rs` 覆盖 CSRF、初始化、鉴权、工作流/规则/库存/设置 CRUD、SPA fallback。
- 前端：`npm run build` 包含 `tsc --noEmit` 类型检查。

## 旧版本

旧 Node/Angular 项目完整保留在 `legacy/` 目录，已被 `.gitignore` 忽略，不参与构建。
