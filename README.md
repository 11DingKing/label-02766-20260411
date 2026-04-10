# RhaiForge

基于 Rust 的任务编排与管理系统，内嵌 Rhai 脚本引擎、PostgreSQL 持久化存储，以及 Vue 3 Web 管理控制台。

## 1. How to Run

### 使用 Docker（推荐）

```bash
docker-compose up --build -d
```

启动完成后访问：

| 服务 | 地址 |
|------|------|
| Web 管理界面 | http://localhost:8081 |
| REST API | http://localhost:8080 |
| PostgreSQL | localhost:5432 |

### 本地开发

**前置条件**：Rust 1.75+、PostgreSQL 16、Node.js 18+

**1. 启动 PostgreSQL**

```bash
docker run -d --name rhaiforge-pg \
  -e POSTGRES_USER=rhaiforge \
  -e POSTGRES_PASSWORD=rhaiforge_secret \
  -e POSTGRES_DB=rhaiforge \
  -p 5432:5432 \
  postgres:16-alpine
```

**2. 配置并启动后端**

```bash
cd backend
cp .env.example .env   # 根据需要修改 JWT_SECRET 和 DATABASE_URL
cargo run
```

**3. 启动前端**

```bash
cd frontend-admin
npm install
npm run dev
```

---

## 2. Services

| 服务 | 端口 | 说明 |
|------|------|------|
| frontend-admin | 8081 | Vue 3 管理界面（Nginx） |
| backend | 8080 | Rust Axum REST API |
| postgres | 5432 | PostgreSQL 16 数据库 |

数据库在后端首次启动时自动初始化（建表 + 默认账号 + 示例数据），无需手动执行 SQL。

---

## 3. 测试账号

| 角色 | 用户名 | 密码 | 说明 |
|------|--------|------|------|
| 管理员 | `admin` | `admin123` | 拥有所有权限，含用户管理 |
| 普通用户 | `user` | `user123` | 任务与脚本读写权限 |

> **安全提示**：非开发环境请在首次登录后立即修改密码，并在 `.env` 中更换 `JWT_SECRET`。

---

## 4. 题目内容

Initialize a Rust-based task orchestration and management system with the following requirements: 

1. Core Functionality: 
- Implement flexible task editing and management capabilities 
- Integrate a scripting engine using Rhai (Rust's embedded scripting language) 
- Develop a database system to persistently store scripts and task configurations 
- Create a web-based management interface for editing and managing tasks and scripts 

2. System Architecture: 
- Design a modular architecture with clear separation between: 
- Web interface layer 
- Task management and orchestration engine 
- Script execution environment (Rhai integration) 
- Database persistence layer 

3. Web Interface Requirements: 
- Develop a responsive web application for: 
- Creating, editing, and deleting tasks 
- Writing, testing, and managing Rhai scripts 
- Scheduling task execution 
- Monitoring task execution status and history 
- User authentication and authorization 

4. Task Orchestration Features: 
- Support for task scheduling (one-time, recurring) 
- Task dependency management 
- Parallel and sequential task execution 
- Task parameterization and variable passing 
- Comprehensive logging of task execution 

5. Scripting Engine Requirements: 
- Rhai script execution environment with: 
- Sandboxed execution for security 
- Custom functions and modules for task operations 
- Error handling and reporting 
- Script versioning and rollback capabilities 

6. Database Requirements: 
- Design schema for storing: 
- Task definitions and metadata 
- Rhai scripts with version history 
- Execution logs and results 
- User accounts and permissions 

7. Technical Specifications: 
- Implement using Rust programming language 
- Use appropriate Rust crates for web framework, database access, and Rhai integration 
- Ensure system security, performance, and reliability 
- Provide documentation for setup, configuration, and usage 

The system should provide similar functionality to the Java-based Magic API project, but implemented in Rust with Rhai scripting integration for task orchestration and management.

---

## 5. 项目结构

```
label-02766/
├── backend/
│   ├── Cargo.toml              # Rust 依赖（Axum · SQLx · Rhai · Tokio…）
│   ├── Dockerfile              # 多阶段构建（musl 静态链接）
│   ├── .env.example            # 环境变量模板
│   ├── sql/schema.sql          # PostgreSQL DDL（启动时自动执行）
│   └── src/
│       ├── main.rs             # Axum 路由 · 服务引导
│       ├── config.rs           # 环境变量配置
│       ├── db.rs               # 连接池 · schema 初始化 · 示例数据
│       ├── error.rs            # AppError → HTTP 响应映射
│       ├── models/             # SQLx FromRow 实体（task · script · execution · user）
│       ├── dto/                # 请求 / 响应 DTO（含 validator 校验）
│       ├── handlers/           # HTTP Handler（auth · task · script · execution · dashboard）
│       ├── services/
│       │   ├── auth.rs         # JWT 签发 / 验证 · BCrypt
│       │   ├── task.rs         # 任务 CRUD · 依赖管理
│       │   ├── script.rs       # 脚本 CRUD · 版本历史
│       │   ├── executor.rs     # Rhai 沙箱（spawn_blocking · 自定义函数）
│       │   └── scheduler.rs    # Cron · 单次定时调度
│       └── middleware/         # auth_middleware · admin_middleware
├── frontend-admin/
│   ├── Dockerfile              # Node 构建 + Nginx 服务
│   ├── nginx.conf
│   ├── package.json
│   └── src/
│       ├── views/              # DashboardView · TaskListView · ScriptEditorView
│       │                       # ExecutionLogView · LoginView · UserManagementView
│       ├── api/                # Axios 封装（auth · task · script · execution）
│       ├── stores/             # Pinia 状态管理（auth · task · script）
│       ├── router/             # Vue Router（含 beforeEach 鉴权守卫）
│       ├── layouts/            # MainLayout（侧边栏 + 顶栏）
│       └── styles/             # tokens.css（Design Tokens）· global.css
├── docs/
│   ├── project_design.md       # 系统设计文档（架构图 · ER 图 · 接口清单）
│   └── api_documentation.md    # 完整 REST API 参考
├── docker-compose.yml          # 一键编排（postgres · backend · frontend-admin）
└── README.md
```

---

## 6. 功能清单

### 任务管理
- [x] 任务 CRUD（名称、描述、脚本关联、优先级、超时设置）
- [x] 任务状态机（idle / running / failed）
- [x] 任务依赖管理（下游任务在上游完成后才可执行）
- [x] 手动触发执行
- [x] 取消正在运行的任务
- [x] 任务参数化（JSONB 参数 → Rhai Scope 注入）

### 调度
- [x] 手动调度（manual）
- [x] 单次定时触发（one_time + scheduled_at）
- [x] 循环 Cron 调度（recurring + cron_expression）
- [x] 调度器与依赖检查集成

### Rhai 脚本引擎
- [x] 沙箱化执行（操作码上限 · 字符串/数组/Map 大小限制）
- [x] 自定义宿主函数：`log_*`、`str_*`、`math_*`、`now_*`、`json_stringify`、`gen_uuid`、`env_get`、`sleep_ms`
- [x] 脚本在线测试（不持久化结果）
- [x] 脚本版本历史记录
- [x] 一键版本回滚
- [x] Monaco Editor 集成（语法高亮 · 代码补全）

### 执行日志
- [x] 每次执行持久化记录（输出 · 错误 · 时长 · 触发来源 · 参数快照）
- [x] 执行历史列表（支持筛选/分页）
- [x] 仪表盘实时统计（任务总数 · 执行次数 · 成功率 · 最近记录）

### 用户与权限
- [x] JWT 认证（HS256 · 24 小时有效期）
- [x] BCrypt 密码哈希（cost=12）
- [x] 双角色（admin / user）
- [x] Admin 专属用户管理界面（创建 · 修改 · 停用）

### 工程
- [x] Docker Compose 一键部署
- [x] 自动初始化数据库 schema + 默认账号 + 示例脚本与任务
- [x] 统一 REST API 响应格式（`{ code, message, data }`）
- [x] 全局异常处理（AppError → HTTP 状态码 + 中文错误消息）
- [x] CORS 配置（开发/生产均可用）
- [x] 结构化日志（tracing 框架）

---

## 环境变量参考

| 变量 | 默认值 | 说明 |
|------|--------|------|
| `DATABASE_URL` | `postgres://rhaiforge:rhaiforge_secret@localhost:5432/rhaiforge` | PostgreSQL 连接串 |
| `JWT_SECRET` | *(弱默认值，生产必须修改)* | HS256 签名密钥 |
| `JWT_EXPIRATION_HOURS` | `24` | Token 有效期（小时） |
| `SERVER_HOST` | `0.0.0.0` | 监听地址 |
| `SERVER_PORT` | `8080` | 监听端口 |
| `RHAI_MAX_OPERATIONS` | `1000000` | Rhai 每次执行最大操作码数 |
| `RHAI_MAX_EXECUTION_TIME` | `300` | Rhai 执行软性时间限制（秒） |
| `RUST_LOG` | `info` | 日志过滤（如 `debug,rhaiforge_backend=trace`） |

脚本内部可通过 `env_get("RHAI_XXX")` 读取 `RHAI_` 前缀的环境变量；其他变量（如 DATABASE_URL）对脚本不可见，防止泄露。

---

## Rhai 脚本速查

### 可用宿主函数

| 类别 | 函数 | 示例 |
|------|------|------|
| 日志 | `log_info(msg)` `log_warn(msg)` `log_error(msg)` `log_debug(msg)` | `log_info("hello")` |
| 字符串 | `str_upper` `str_lower` `str_trim` `str_contains` `str_replace` `str_split` | `str_upper("hi")` → `"HI"` |
| 数学 | `math_abs` `math_max` `math_min` `math_round` | `math_max(3, 7)` → `7` |
| 日期 | `now_timestamp()` `now_datetime()` `format_timestamp(ts)` | `now_datetime()` → `"2025-01-01 12:00:00"` |
| 工具 | `json_stringify(map)` `json_parse(s)` `gen_uuid()` `env_get(key)` `sleep_ms(ms)` | `gen_uuid()` → UUID v4 |

### 沙箱限制

| 限制 | 值 |
|------|----|
| 最大操作码 | 1,000,000 |
| 最大字符串长度 | 1,000,000 |
| 最大数组元素 | 10,000 |
| 最大 Map 条目 | 10,000 |
| sleep_ms 上限 | 5,000 ms |

### 任务依赖规则

- 仅当所有上游依赖均已**至少成功执行过一次**，且当前状态不为 `running`/`failed` 时，下游任务才可执行
- 循环调度的任务同样在执行前检查依赖状态

---

## 技术栈

| 层次 | 技术 |
|------|------|
| 后端语言 | Rust 2021 |
| HTTP 框架 | Axum 0.7 |
| 异步运行时 | Tokio 1 |
| 脚本引擎 | Rhai 1.19（sync feature） |
| 数据库 | PostgreSQL 16 via SQLx 0.8 |
| 认证 | JWT（jsonwebtoken 9）+ BCrypt |
| 调度 | tokio-cron-scheduler 0.13 |
| 前端 | Vue 3 + TypeScript + Element Plus |
| 代码编辑器 | Monaco Editor |
| 容器化 | Docker + Docker Compose |
