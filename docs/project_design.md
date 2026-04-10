# 项目设计文档 - RhaiForge Task Orchestration System

## 1. 系统架构

```mermaid
flowchart TD
    subgraph Client["前端 (Vue 3 + Element Plus)"]
        UI[Web管理界面]
        ME[Monaco Editor<br/>脚本编辑器]
        DASH[仪表盘<br/>监控面板]
    end

    subgraph Gateway["API 网关层 (Axum)"]
        AUTH_MW[JWT 认证中间件]
        CORS[CORS 配置]
        LOGGER[请求日志]
    end

    subgraph Handlers["路由处理层"]
        H_AUTH[认证路由]
        H_TASK[任务路由]
        H_SCRIPT[脚本路由]
        H_EXEC[执行路由]
        H_USER[用户路由]
        H_DASH[仪表盘路由]
    end

    subgraph Services["业务逻辑层"]
        S_AUTH[认证服务<br/>JWT + BCrypt]
        S_TASK[任务管理服务]
        S_SCRIPT[脚本管理服务<br/>版本控制]
        S_EXEC[执行引擎服务<br/>Rhai 沙箱]
        S_SCHED[调度器服务<br/>Cron 调度]
    end

    subgraph Data["数据持久层 (SQLx + PostgreSQL)"]
        DB[(PostgreSQL)]
    end

    UI --> AUTH_MW
    ME --> AUTH_MW
    DASH --> AUTH_MW
    AUTH_MW --> CORS
    CORS --> LOGGER
    LOGGER --> Handlers
    H_AUTH --> S_AUTH
    H_TASK --> S_TASK
    H_SCRIPT --> S_SCRIPT
    H_EXEC --> S_EXEC
    H_DASH --> S_TASK
    S_AUTH --> DB
    S_TASK --> DB
    S_SCRIPT --> DB
    S_EXEC --> DB
    S_SCHED --> S_EXEC
    S_SCHED --> S_TASK
```

## 2. 数据模型

```mermaid
erDiagram
    USERS {
        uuid id PK
        varchar username UK
        varchar password_hash
        varchar email
        varchar role
        boolean is_active
        timestamptz created_at
        timestamptz updated_at
    }

    SCRIPTS {
        uuid id PK
        varchar name
        text description
        text content
        int version
        boolean is_active
        uuid created_by FK
        timestamptz created_at
        timestamptz updated_at
    }

    SCRIPT_VERSIONS {
        uuid id PK
        uuid script_id FK
        int version
        text content
        text change_note
        uuid created_by FK
        timestamptz created_at
    }

    TASKS {
        uuid id PK
        varchar name
        text description
        uuid script_id FK
        varchar schedule_type
        varchar cron_expression
        timestamptz scheduled_at
        jsonb parameters
        varchar status
        int priority
        int max_retries
        int timeout_seconds
        boolean is_active
        uuid created_by FK
        timestamptz created_at
        timestamptz updated_at
    }

    TASK_DEPENDENCIES {
        uuid id PK
        uuid task_id FK
        uuid depends_on_task_id FK
    }

    EXECUTION_LOGS {
        uuid id PK
        uuid task_id FK
        uuid script_id FK
        int script_version
        varchar status
        timestamptz started_at
        timestamptz completed_at
        bigint duration_ms
        text output
        text error_message
        jsonb parameters
        uuid triggered_by FK
        varchar trigger_type
    }

    USERS ||--o{ SCRIPTS : creates
    USERS ||--o{ TASKS : creates
    USERS ||--o{ EXECUTION_LOGS : triggers
    SCRIPTS ||--o{ SCRIPT_VERSIONS : has_versions
    SCRIPTS ||--o{ TASKS : assigned_to
    TASKS ||--o{ TASK_DEPENDENCIES : depends_on
    TASKS ||--o{ EXECUTION_LOGS : produces
    SCRIPTS ||--o{ EXECUTION_LOGS : executed_as
```

## 3. 接口清单

### 认证模块
- `POST /api/auth/login` - 用户登录，返回 JWT Token
- `POST /api/auth/register` - 用户注册（管理员操作）
- `GET /api/auth/me` - 获取当前用户信息

### 任务管理模块
- `GET /api/tasks` - 分页获取任务列表（支持筛选）
- `POST /api/tasks` - 创建新任务
- `GET /api/tasks/:id` - 获取任务详情
- `PUT /api/tasks/:id` - 更新任务
- `DELETE /api/tasks/:id` - 删除任务
- `POST /api/tasks/:id/execute` - 手动执行任务
- `POST /api/tasks/:id/cancel` - 取消正在运行的任务

### 脚本管理模块
- `GET /api/scripts` - 分页获取脚本列表
- `POST /api/scripts` - 创建新脚本
- `GET /api/scripts/:id` - 获取脚本详情
- `PUT /api/scripts/:id` - 更新脚本内容（自动创建新版本）
- `DELETE /api/scripts/:id` - 删除脚本
- `POST /api/scripts/:id/test` - 沙箱测试执行脚本
- `GET /api/scripts/:id/versions` - 获取脚本版本历史
- `POST /api/scripts/:id/rollback/:version` - 回滚到指定版本

### 执行日志模块
- `GET /api/executions` - 分页获取执行日志
- `GET /api/executions/:id` - 获取执行详情

### 用户管理模块（管理员）
- `GET /api/users` - 获取用户列表
- `POST /api/users` - 创建用户
- `PUT /api/users/:id` - 更新用户信息
- `DELETE /api/users/:id` - 删除用户

### 仪表盘模块
- `GET /api/dashboard/stats` - 获取仪表盘统计数据

## 4. 页面清单

| 页面 | 路由 | 功能描述 |
|------|------|---------|
| 登录页 | `/login` | 用户认证登录 |
| 仪表盘 | `/dashboard` | 系统概览、任务统计、最近执行记录、快捷操作 |
| 任务列表 | `/tasks` | 任务的 CRUD 操作、筛选排序、批量操作 |
| 任务详情 | `/tasks/:id` | 任务配置编辑、依赖管理、执行历史、手动触发 |
| 脚本列表 | `/scripts` | 脚本的 CRUD 操作、版本管理 |
| 脚本编辑器 | `/scripts/:id/edit` | Monaco Editor 编写 Rhai 脚本、实时测试、版本对比 |
| 执行日志 | `/executions` | 执行记录查询、输出查看、状态过滤 |
| 用户管理 | `/users` | 用户账号管理、角色分配（管理员专属） |

## 5. 前端设计规范（遵循 frontend-master 标准）

### 5.1 设计方向
- **美学风格**：赛博控制台（Cyber Console）— 深色基底 + 霓虹强调色 + 终端质感，专为技术型工具打造
- **设计关键词**：科技感、精准、高密度信息、终端风、专业工具
- **情绪参考**：结合 Grafana 的数据可视化密度 + VS Code 的代码编辑体验 + Vercel 的极简优雅

### 5.2 色彩体系
- **主色 (Primary)**：`#6366F1` (Indigo-500) — 主要操作按钮、活跃导航、重要链接
- **辅色 (Secondary)**：`#8B5CF6` (Violet-500) — 次要操作、标签、徽章
- **强调色 (Accent)**：`#F59E0B` (Amber-500) — 警告、重要提示、执行状态
- **成功色 (Success)**：`#10B981` (Emerald-500) — 成功状态、完成标记
- **错误色 (Error)**：`#EF4444` (Red-500) — 错误状态、危险操作
- **信息色 (Info)**：`#3B82F6` (Blue-500) — 信息提示、链接
- **中性色阶梯**：
  - 50: `#F8FAFC` | 100: `#F1F5F9` | 200: `#E2E8F0` | 300: `#CBD5E1`
  - 400: `#94A3B8` | 500: `#64748B` | 600: `#475569` | 700: `#334155`
  - 800: `#1E293B` | 900: `#0F172A` | 950: `#020617`
- **60-30-10 法则**：60% 深色背景 (#0F172A ~ #1E293B) / 30% 中性内容色 (#334155 ~ #475569) / 10% 强调色 (#6366F1)

### 5.3 字体体系
- **标题字体**：`Space Grotesk` (Google Fonts) — 几何感科技风无衬线
- **正文字体**：`DM Sans` (Google Fonts) — 清晰易读的现代无衬线
- **代码字体**：`JetBrains Mono` (Google Fonts) — 专业等宽字体，脚本编辑器专用
- **字号阶梯**：xs(12px) / sm(14px) / base(16px) / lg(18px) / xl(20px) / 2xl(24px) / 3xl(30px) / 4xl(36px)
- **行高**：正文 1.6 / 标题 1.2 / 代码 1.5
- **字重**：Regular(400) / Medium(500) / Semibold(600) / Bold(700)

### 5.4 间距与布局
- **基准单位**：4px
- **间距阶梯**：4 / 8 / 12 / 16 / 24 / 32 / 48 / 64 px
- **布局方案**：CSS Grid 主布局（侧边栏 + 内容区），Flex 子布局
- **响应式断点**：sm(640px) / md(768px) / lg(1024px) / xl(1280px) / 2xl(1536px)
- **侧边栏宽度**：折叠 64px / 展开 240px
- **内容区最大宽度**：1440px

### 5.5 组件规范
- **圆角**：sm(4px) / md(8px) / lg(12px) / xl(16px) / full(9999px)
- **阴影层级**：
  - sm: `0 1px 2px rgba(0,0,0,0.3)`
  - md: `0 4px 6px rgba(0,0,0,0.4)`
  - lg: `0 10px 15px rgba(0,0,0,0.5)`
  - xl: `0 20px 25px rgba(0,0,0,0.6)`
  - glow: `0 0 20px rgba(99,102,241,0.3)` (主色发光效果)
- **边框**：`1px solid rgba(148,163,184,0.1)` (微妙边界)
- **卡片样式**：背景 `#1E293B` / 边框 `rgba(148,163,184,0.08)` / hover 时边框亮度提升 + 微妙发光

### 5.6 动效规范
- **过渡时长**：快 150ms / 中 250ms / 慢 400ms
- **缓动函数**：`cubic-bezier(0.4, 0, 0.2, 1)` (Material ease) / `cubic-bezier(0.34, 1.56, 0.64, 1)` (弹性)
- **三层动效**：
  - 页面级：路由切换 fade + slideUp (250ms)，首屏卡片交错入场 (stagger 80ms)
  - 区块级：数据卡片从下方滑入 + 淡入 (400ms)，列表项交错入场 (stagger 50ms)
  - 元素级：按钮 hover 微上浮 + 发光，输入框 focus 边框渐变发光，状态徽章脉冲动画

### 5.7 平台适配说明
- **目标平台**：Web (桌面优先，响应式适配平板)
- **交互范式**：鼠标 hover + 键盘快捷键 (技术用户偏好)
- **特殊处理**：Monaco Editor 需全屏/分屏模式支持，长列表虚拟滚动优化

## 6. 核心业务流程

```mermaid
flowchart TD
    START([用户登录]) --> DASH[进入仪表盘]
    DASH --> CREATE_SCRIPT[创建/编辑 Rhai 脚本]
    DASH --> CREATE_TASK[创建/编辑任务]
    DASH --> VIEW_LOGS[查看执行日志]

    CREATE_SCRIPT --> TEST_SCRIPT{测试脚本}
    TEST_SCRIPT -->|成功| SAVE_SCRIPT[保存脚本<br/>自动版本化]
    TEST_SCRIPT -->|失败| FIX_SCRIPT[修复脚本] --> TEST_SCRIPT
    SAVE_SCRIPT --> CREATE_TASK

    CREATE_TASK --> BIND_SCRIPT[绑定脚本]
    BIND_SCRIPT --> SET_SCHEDULE{设置调度}
    SET_SCHEDULE -->|手动| MANUAL_EXEC[手动触发执行]
    SET_SCHEDULE -->|定时| CRON_SCHEDULE[Cron 定时调度]
    SET_SCHEDULE -->|一次性| ONE_TIME[指定时间执行]

    MANUAL_EXEC --> EXECUTE
    CRON_SCHEDULE --> EXECUTE
    ONE_TIME --> EXECUTE

    EXECUTE[Rhai 沙箱执行] --> RESULT{执行结果}
    RESULT -->|成功| LOG_SUCCESS[记录成功日志<br/>status: completed]
    RESULT -->|失败| RETRY{重试?}
    RETRY -->|是| EXECUTE
    RETRY -->|否| LOG_FAIL[记录失败日志<br/>status: failed]

    LOG_SUCCESS --> VIEW_LOGS
    LOG_FAIL --> VIEW_LOGS
    VIEW_LOGS --> END([操作完成])
```
