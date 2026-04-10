# RhaiForge API 文档

Base URL: `http://localhost:8080/api`

## 认证

所有需要认证的接口需在请求头中携带:
```
Authorization: Bearer <token>
```

## 统一响应格式

```json
{
  "code": 200,
  "message": "success",
  "data": { ... }
}
```

---

## 认证模块

### POST /auth/login
用户登录

**请求体:**
```json
{
  "username": "admin",
  "password": "admin123"
}
```

**响应:**
```json
{
  "code": 200,
  "message": "success",
  "data": {
    "token": "eyJ...",
    "token_type": "Bearer",
    "expires_in": 86400
  }
}
```

### GET /auth/me
获取当前用户信息 (需认证)

### POST /auth/register
创建用户 (需管理员权限)

**请求体:**
```json
{
  "username": "newuser",
  "password": "password123",
  "email": "user@example.com",
  "role": "user"
}
```

---

## 任务管理模块

### GET /tasks
分页获取任务列表

**查询参数:** `page`, `page_size`, `keyword`, `status`

### POST /tasks
创建任务

**请求体:**
```json
{
  "name": "数据备份任务",
  "description": "每日自动备份数据",
  "script_id": "uuid",
  "schedule_type": "recurring",
  "cron_expression": "0 0 2 * * *",
  "parameters": { "target": "backup" },
  "priority": 5,
  "max_retries": 3,
  "timeout_seconds": 600,
  "dependency_ids": []
}
```

### GET /tasks/:id
获取任务详情

### PUT /tasks/:id
更新任务

### DELETE /tasks/:id
删除任务

### POST /tasks/:id/execute
手动执行任务

**请求体:**
```json
{
  "parameters": { "override_key": "value" }
}
```

### POST /tasks/:id/cancel
取消运行中的任务

---

## 脚本管理模块

### GET /scripts
分页获取脚本列表

### POST /scripts
创建脚本

**请求体:**
```json
{
  "name": "Hello World",
  "description": "示例脚本",
  "content": "let msg = \"Hello!\";\nprint(msg);\nmsg"
}
```

### GET /scripts/:id
获取脚本详情

### PUT /scripts/:id
更新脚本 (自动创建新版本)

**请求体:**
```json
{
  "content": "let x = 42;\nprint(x);",
  "change_note": "更新计算逻辑"
}
```

### DELETE /scripts/:id
删除脚本

### POST /scripts/:id/test
沙箱测试脚本

**请求体:**
```json
{
  "content": "let x = 1 + 2;\nprint(x);",
  "parameters": { "name": "test" }
}
```

**响应:**
```json
{
  "code": 200,
  "data": {
    "success": true,
    "output": "3\n=> 3",
    "error": null,
    "duration_ms": 2
  }
}
```

### GET /scripts/:id/versions
获取版本历史

### POST /scripts/:id/rollback/:version
回滚到指定版本

---

## 执行日志模块

### GET /executions
分页获取执行日志

**查询参数:** `page`, `page_size`, `keyword`, `status`

### GET /executions/:id
获取执行详情

---

## 用户管理模块 (需管理员)

### GET /users
获取用户列表

### PUT /users/:id
更新用户

### DELETE /users/:id
删除用户

---

## 仪表盘模块

### GET /dashboard/stats
获取仪表盘统计

**响应:**
```json
{
  "code": 200,
  "data": {
    "total_tasks": 10,
    "active_tasks": 8,
    "total_scripts": 5,
    "total_executions": 42,
    "running_executions": 1,
    "success_rate": 85.7,
    "recent_executions": [...]
  }
}
```
