# GoofishCBot

闲鱼卡密机器人：多账号托管、自动回复（AI）、自动发货、订单管理、可视化工作流。
全新重构版：**Rust 多 crate 后端 + React/MUI 前端 + 单二进制内嵌 SPA + 全新 SQLite schema**。

> 本项目仅供学习交流使用，禁止用于商业或非法用途。使用本项目所产生的一切后果由使用者自行承担。

## 技术栈

| 层 | 技术 |
|---|---|
| 后端 | Rust 1.85+、axum 0.8、tokio、rusqlite (SQLite bundled)、reqwest、tokio-tungstenite |
| 前端 | React 19、Vite、TypeScript、MUI 7、React Flow (`@xyflow/react`)、TanStack Query、Biome（lint + format） |
| 认证与安全 | Argon2id 密码、Session Cookie、CSRF 同源校验、登录限流、AES-256-GCM 加密存储 Cookie / AI Key |
| 部署 | 前端 `dist` 由 `rust-embed` 编入后端，单二进制运行 |

## 目录结构

```
.
├── Cargo.toml                # Cargo workspace
├── crates/                   # 多 crate 后端
│   ├── gcbot-core/           # 领域模型、错误、事件、加密/密码/会话
│   ├── gcbot-storage/        # SQLite 连接池、迁移执行器、repositories
│   ├── gcbot-goofish/        # 闲鱼协议：WS、msgpack、签名、MTOP、多账号管理
│   ├── gcbot-ai/             # OpenAI 兼容 AI 客户端、tool loop、Tool trait
│   ├── gcbot-observability/  # tracing 日志、脱敏、日志读取
│   ├── gcbot-automation/     # 消息流水线、订单同步、自动回复/发货、工作流引擎、AI 工具
│   ├── gcbot-api/            # axum 路由、DTO、鉴权/CSRF 中间件、/ws、静态资源
│   └── gcbot-app/            # 可执行入口、配置、bootstrap、优雅退出（产物名 gcbot）
├── migrations/               # 6 个全新 SQLite 迁移（编译进二进制）
├── frontend/                 # React + MUI + React Flow SPA
├── scripts/                  # build / dev / check
├── docs/                     # 架构与开发文档
├── legacy/                   # 旧版本（已 gitignore，不参与构建）
├── data/                     # 运行时数据（gitignore）
└── logs/                     # 运行时日志（gitignore）
```

## 快速开始

要求：Rust 1.85+、Node.js 20+、pnpm 12+。

```bash
# 1. 配置
cp .env.example .env
# 建议设置 APP_SECRET_KEY（openssl rand -base64 32）；留空会用 data/master.key 自动生成

# 2. 开发模式（需要两个终端）
# 终端 A：启动后端（自动读取 .env）
cargo run -p gcbot-app
# 终端 B：启动 Vite 开发服务器（代理 /api 与 /ws 到 18427）
cd frontend && pnpm install --frozen-lockfile && pnpm dev

# 3. 浏览器打开 http://localhost:5173（开发）或 http://localhost:18427（后端托管构建产物）
# 首次访问进入“初始化系统”，创建管理员账号
```

## 构建与部署（单二进制）

```bash
./scripts/build.sh
# 产物：target/release/gcbot
# 运行（需保证 data/ logs/ 可写，或通过环境变量指定）
./target/release/gcbot
```

Docker / Podman Compose（使用远程镜像，不在本地构建）：

```bash
# Docker
docker compose pull
docker compose up -d

# Podman
podman compose pull
podman compose up -d

# 访问 http://localhost:18427 完成首次初始化
# 数据与日志保存在命名卷 gcbot-data、gcbot-logs
# 加密主密钥首次启动时自动随机生成，保存在 gcbot-data 卷的 master.key 中
# 如需指定其他镜像，可设置 GCBOT_IMAGE，例如 haiyewei/gcbot:latest
# 如需修改端口，可设置 PORT，例如 PORT=8080 docker compose up -d
```

`pull_policy` 默认为 `missing`：镜像拉取成功过一次后，即使离线也可以直接 `up -d` 启动；更新镜像时手动重新 `pull`。

### 内地网络 / 代理拉取

Compose 本身不能为拉取镜像单独配置代理，需要让 Docker daemon 或 Podman 走代理，或改用可访问的镜像仓库。

Podman（无 daemon，直接给 pull 命令设置代理即可）：

```bash
HTTP_PROXY=http://127.0.0.1:7890 HTTPS_PROXY=http://127.0.0.1:7890 \
  podman pull ghcr.io/haiyewei/gcbot:latest
podman compose up -d
```

Docker 需要给 daemon 配置代理（`/etc/systemd/system/docker.service.d/http-proxy.conf`）：

```ini
[Service]
Environment="HTTP_PROXY=http://127.0.0.1:7890"
Environment="HTTPS_PROXY=http://127.0.0.1:7890"
Environment="NO_PROXY=localhost,127.0.0.1"
```

```bash
sudo systemctl daemon-reload && sudo systemctl restart docker
docker compose pull && docker compose up -d
```

也可以使用镜像源 / 私有仓库，通过 `GCBOT_IMAGE` 指定（注意 `image` 必须是镜像引用，不要带 `https://`）：

```bash
GCBOT_IMAGE=haiyewei/gcbot:latest podman compose pull
GCBOT_IMAGE=registry.example.com/haiyewei/gcbot:v0.1.0 podman compose up -d
```

Docker 单容器（使用远程镜像）：

```bash
docker pull ghcr.io/haiyewei/gcbot:latest
docker run -d -p 18427:18427 \
  -v gcbot-data:/app/data -v gcbot-logs:/app/logs \
  ghcr.io/haiyewei/gcbot:latest
```

如需自行管理主密钥，可通过 `APP_SECRET_KEY` 环境变量提供（`openssl rand -base64 32`）；设置 `REQUIRE_APP_SECRET_KEY=true` 可强制要求显式配置。

发布流程：推送 `v*` 标签触发 `.github/workflows/release.yml` 构建多平台二进制并发布 GitHub Release，随后自动触发 `.github/workflows/docker.yml` 直接下载 Release 中已构建好的 Linux musl 二进制制作镜像，并推送 `linux/amd64`、`linux/arm64` 镜像到 Docker Hub 与 GHCR（镜像名 `gcbot`）。也可在 Actions 中手动执行 Docker Publish 并指定 `release_tag`。

## 环境变量

| 变量 | 默认值 | 说明 |
|---|---|---|
| `HOST` | `0.0.0.0` | 监听地址 |
| `PORT` | `18427` | 监听端口 |
| `DATA_DIR` | `data` | 数据目录（默认存放主密钥） |
| `DB_PATH` | `data/app.db` | SQLite 路径 |
| `LOG_DIR` | `logs` | 日志目录 |
| `LOG_LEVEL` | `info` | tracing 过滤级别 |
| `LOG_RETENTION_DAYS` | `30` | 日志保留天数 |
| `SESSION_TTL_HOURS` | `168` | 会话有效期（数据库设置可覆盖） |
| `APP_SECRET_KEY` | 空 | 加密主密钥；空则自动生成 `data/master.key` |
| `REQUIRE_APP_SECRET_KEY` | `false` | 为 true 时未配置 APP_SECRET_KEY 将拒绝启动；默认留空时自动随机生成 `DATA_DIR/master.key` |
| `COOKIE_SECURE` | `false` | 为 Session Cookie 添加 `Secure` 标记（HTTPS 反代后开启） |
| `TRUST_PROXY` | `false` | 仅可信反代后开启，信任 `X-Forwarded-For/Proto` |

## 主要功能与 API

- 认证：`POST /api/v1/auth/setup`、`/auth/login`、`/auth/logout`、`GET /auth/status`、`/auth/me`
- 系统：`GET /healthz`、`GET /system/dashboard`、`GET/PATCH /system/settings`、`POST /system/ai/test`
- 账号：`GET/POST /api/v1/accounts`、`PATCH/DELETE /accounts/{id}`、`POST /accounts/{id}/connect|disconnect|restart`、`GET /accounts/{id}/goods`
- 订单：`GET /orders`、`GET /orders/{id}`、`POST /orders/{id}/refresh|ship`
- 会话：`GET/POST /conversations`、`GET/POST /conversations/{id}/messages`、`POST /conversations/{id}/images`、`POST /conversations/{id}/history`、`POST /conversations/{id}/read`
- 自动回复：`GET/POST /autoreply-rules`、`PATCH/DELETE /autoreply-rules/{id}`
- 自动发货：`GET/POST /autosell-rules`、`GET/PATCH/DELETE /autosell-rules/{id}`、`/autosell-rules/{id}/stock`、`DELETE /stock/{id}`、`GET /delivery-logs`
- 工作流：`GET/POST /workflows`、`GET/PATCH/DELETE /workflows/{id}`、`POST /workflows/{id}/validate|default`、`GET /workflows/{id}/executions`、`GET /workflow-executions/{id}`
- 日志：`GET /logs`
- WebSocket：`/ws`（需登录），推送 `account.status`、`conversation.message`、`order.updated`、`workflow.execution`、`delivery.completed`

写请求需要 `X-Requested-With: XMLHttpRequest` 或同源 `Origin`（CSRF 防护）。

## 数据库

全新 19 张表，详见 `docs/architecture.md` 与 `migrations/*.sql`：

- 认证/配置：`users`、`sessions`、`settings`、`secrets`、`audit_logs`
- 账号：`accounts`、`account_credentials`、`account_status`
- 消息：`conversations`、`messages`、`user_avatars`
- 订单：`orders`
- 自动化：`autoreply_rules`、`autosell_rules`、`stock_items`、`delivery_logs`
- 工作流：`workflows`、`workflow_executions`、`workflow_steps`

迁移 SQL 位于根目录 `migrations/`，通过 `include_str!` 编译进 `gcbot-storage`，启动时自动执行。

## 测试与检查

```bash
./scripts/check.sh
# 等价于：前端 pnpm check（biome check）+ pnpm typecheck + pnpm build + cargo test --workspace

# 前端单独执行
cd frontend
pnpm install --frozen-lockfile
pnpm check          # biome check（lint + format + import 排序）
pnpm check:fix      # biome check --write 自动修复
pnpm format         # biome format --write
pnpm lint           # biome lint
```

## 工作流

- 编辑器基于 React Flow，节点类型：触发、条件判断、延迟、通知、发货、标记发货、等待回复。
- 后端执行引擎为显式状态机：执行记录写入 `workflow_executions`，每步写入 `workflow_steps`；`autoreply` 节点进入 `waiting` 后可按关键词恢复；`condition` 节点真实求值表达式并走 `output_1`（成立）/ `output_2`（不成立）。
- 支持的受限表达式：`order.price`、`order.quantity`、`order.goodsName`、`order.goodsId`、`order.buyerNick`、`order.status`，支持比较运算与 `.includes("...")`。

## License

GPL-3.0 © 2025 haiyewei
