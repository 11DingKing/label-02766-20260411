// -*- coding: utf-8 -*-
use sqlx::PgPool;
use std::collections::HashMap;
use uuid::Uuid;

use crate::dto::common::{PageRequest, PageResponse};
use crate::dto::task::*;
use crate::error::AppError;
use crate::models::{Task, TaskDependency, Script};

pub async fn list_tasks(pool: &PgPool, params: &PageRequest) -> Result<PageResponse<TaskResponse>, AppError> {
    let keyword = params.keyword.as_deref().unwrap_or("");
    let like_pattern = format!("%{}%", keyword);
    let status_filter = params.status.as_deref().unwrap_or("");

    let (total,): (i64,) = if status_filter.is_empty() {
        sqlx::query_as(
            "SELECT COUNT(*) FROM tasks WHERE is_active = true AND (name LIKE $1 OR description LIKE $1)"
        )
        .bind(&like_pattern)
        .fetch_one(pool)
        .await?
    } else {
        sqlx::query_as(
            "SELECT COUNT(*) FROM tasks WHERE is_active = true AND status = $1 AND (name LIKE $2 OR description LIKE $2)"
        )
        .bind(status_filter)
        .bind(&like_pattern)
        .fetch_one(pool)
        .await?
    };

    let tasks = if status_filter.is_empty() {
        sqlx::query_as::<_, Task>(
            "SELECT * FROM tasks WHERE is_active = true AND (name LIKE $1 OR description LIKE $1) ORDER BY priority DESC, updated_at DESC LIMIT $2 OFFSET $3"
        )
        .bind(&like_pattern)
        .bind(params.limit())
        .bind(params.offset())
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as::<_, Task>(
            "SELECT * FROM tasks WHERE is_active = true AND status = $1 AND (name LIKE $2 OR description LIKE $2) ORDER BY priority DESC, updated_at DESC LIMIT $3 OFFSET $4"
        )
        .bind(status_filter)
        .bind(&like_pattern)
        .bind(params.limit())
        .bind(params.offset())
        .fetch_all(pool)
        .await?
    };

    // Batch-load script names to avoid N+1 queries
    let script_ids: Vec<Uuid> = tasks.iter().filter_map(|t| t.script_id).collect();
    let scripts: Vec<Script> = if script_ids.is_empty() {
        vec![]
    } else {
        sqlx::query_as::<_, Script>(
            "SELECT * FROM scripts WHERE id = ANY($1)"
        )
        .bind(&script_ids)
        .fetch_all(pool)
        .await?
    };
    let script_name_map: HashMap<Uuid, String> = scripts.into_iter().map(|s| (s.id, s.name)).collect();

    // Batch-load all task dependencies for this page
    let task_ids: Vec<Uuid> = tasks.iter().map(|t| t.id).collect();
    let all_deps: Vec<TaskDependency> = if task_ids.is_empty() {
        vec![]
    } else {
        sqlx::query_as::<_, TaskDependency>(
            "SELECT * FROM task_dependencies WHERE task_id = ANY($1)"
        )
        .bind(&task_ids)
        .fetch_all(pool)
        .await?
    };
    let mut dep_map: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for dep in all_deps {
        dep_map.entry(dep.task_id).or_default().push(dep.depends_on_task_id);
    }

    let items: Vec<TaskResponse> = tasks.iter().map(|task| {
        let script_name = task.script_id.and_then(|sid| script_name_map.get(&sid).cloned());
        let dependencies = dep_map.get(&task.id).cloned().unwrap_or_default();
        TaskResponse {
            id: task.id,
            name: task.name.clone(),
            description: task.description.clone(),
            script_id: task.script_id,
            script_name,
            schedule_type: task.schedule_type.clone(),
            cron_expression: task.cron_expression.clone(),
            scheduled_at: task.scheduled_at.map(|dt| dt.to_rfc3339()),
            parameters: task.parameters.clone(),
            status: task.status.clone(),
            priority: task.priority,
            max_retries: task.max_retries,
            timeout_seconds: task.timeout_seconds,
            is_active: task.is_active,
            created_by: task.created_by,
            created_at: task.created_at.to_rfc3339(),
            updated_at: task.updated_at.to_rfc3339(),
            dependencies,
        }
    }).collect();

    Ok(PageResponse::new(items, total, params.page.unwrap_or(1), params.limit()))
}

pub async fn get_task(pool: &PgPool, id: &Uuid) -> Result<TaskResponse, AppError> {
    let task = sqlx::query_as::<_, Task>(
        "SELECT * FROM tasks WHERE id = $1 AND is_active = true"
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("任务不存在".to_string()))?;

    build_task_response(pool, &task).await
}

pub async fn create_task(pool: &PgPool, req: &CreateTaskRequest, user_id: &Uuid) -> Result<TaskResponse, AppError> {
    tracing::info!("Creating task: {}", req.name);

    let schedule_type = req.schedule_type.as_deref().unwrap_or("manual");
    if !["manual", "one_time", "recurring"].contains(&schedule_type) {
        return Err(AppError::Validation("调度类型必须是 manual, one_time 或 recurring".to_string()));
    }

    if schedule_type == "recurring" {
        let cron_expr = req.cron_expression.as_deref().unwrap_or("");
        if cron_expr.is_empty() {
            return Err(AppError::Validation("循环调度需要 cron 表达式".to_string()));
        }
        validate_cron_expression(cron_expr)?;
    }

    // Verify script exists if provided
    if let Some(ref script_id) = req.script_id {
        sqlx::query_as::<_, Script>(
            "SELECT * FROM scripts WHERE id = $1 AND is_active = true"
        )
        .bind(script_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound("关联的脚本不存在".to_string()))?;
    }

    let scheduled_at = if let Some(ref at) = req.scheduled_at {
        Some(chrono::DateTime::parse_from_rfc3339(at)
            .map_err(|_| AppError::Validation("scheduled_at 格式错误，需要 RFC3339".to_string()))?
            .with_timezone(&chrono::Utc))
    } else {
        None
    };

    let task = sqlx::query_as::<_, Task>(
        r#"INSERT INTO tasks (name, description, script_id, schedule_type, cron_expression, scheduled_at, parameters, priority, max_retries, timeout_seconds, created_by)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
           RETURNING *"#
    )
    .bind(&req.name)
    .bind(req.description.as_deref().unwrap_or(""))
    .bind(&req.script_id)
    .bind(schedule_type)
    .bind(req.cron_expression.as_deref().unwrap_or(""))
    .bind(scheduled_at)
    .bind(req.parameters.as_ref().unwrap_or(&serde_json::json!({})))
    .bind(req.priority.unwrap_or(0))
    .bind(req.max_retries.unwrap_or(0))
    .bind(req.timeout_seconds.unwrap_or(300))
    .bind(user_id)
    .fetch_one(pool)
    .await?;

    // Add dependencies if provided
    if let Some(ref dep_ids) = req.dependency_ids {
        for dep_id in dep_ids {
            sqlx::query(
                "INSERT INTO task_dependencies (task_id, depends_on_task_id) VALUES ($1, $2) ON CONFLICT DO NOTHING"
            )
            .bind(&task.id)
            .bind(dep_id)
            .execute(pool)
            .await?;
        }
    }

    tracing::info!("Task created: {} ({})", req.name, task.id);
    build_task_response(pool, &task).await
}

pub async fn update_task(pool: &PgPool, id: &Uuid, req: &UpdateTaskRequest) -> Result<TaskResponse, AppError> {
    let existing = sqlx::query_as::<_, Task>(
        "SELECT * FROM tasks WHERE id = $1 AND is_active = true"
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("任务不存在".to_string()))?;

    if let Some(ref schedule_type) = req.schedule_type {
        if !["manual", "one_time", "recurring"].contains(&schedule_type.as_str()) {
            return Err(AppError::Validation("调度类型必须是 manual, one_time 或 recurring".to_string()));
        }
        if schedule_type == "recurring" {
            let cron_expr = req.cron_expression.as_deref()
                .filter(|s| !s.is_empty())
                .or_else(|| if existing.cron_expression.is_empty() { None } else { Some(existing.cron_expression.as_str()) });
            if let Some(expr) = cron_expr {
                validate_cron_expression(expr)?;
            } else {
                return Err(AppError::Validation("循环调度需要 cron 表达式".to_string()));
            }
        }
    } else if let Some(ref cron_expr) = req.cron_expression {
        if !cron_expr.is_empty() {
            validate_cron_expression(cron_expr)?;
        }
    }

    let scheduled_at = if let Some(ref at) = req.scheduled_at {
        if at.is_empty() {
            None
        } else {
            Some(chrono::DateTime::parse_from_rfc3339(at)
                .map_err(|_| AppError::Validation("scheduled_at 格式错误".to_string()))?
                .with_timezone(&chrono::Utc))
        }
    } else {
        existing.scheduled_at
    };

    let task = sqlx::query_as::<_, Task>(
        r#"UPDATE tasks SET
            name = COALESCE($1, name),
            description = COALESCE($2, description),
            script_id = COALESCE($3, script_id),
            schedule_type = COALESCE($4, schedule_type),
            cron_expression = COALESCE($5, cron_expression),
            scheduled_at = $6,
            parameters = COALESCE($7, parameters),
            priority = COALESCE($8, priority),
            max_retries = COALESCE($9, max_retries),
            timeout_seconds = COALESCE($10, timeout_seconds),
            is_active = COALESCE($11, is_active),
            updated_at = NOW()
           WHERE id = $12
           RETURNING *"#
    )
    .bind(&req.name)
    .bind(&req.description)
    .bind(&req.script_id)
    .bind(&req.schedule_type)
    .bind(&req.cron_expression)
    .bind(scheduled_at)
    .bind(&req.parameters)
    .bind(req.priority)
    .bind(req.max_retries)
    .bind(req.timeout_seconds)
    .bind(req.is_active)
    .bind(id)
    .fetch_one(pool)
    .await?;

    // Update dependencies if provided
    if let Some(ref dep_ids) = req.dependency_ids {
        sqlx::query("DELETE FROM task_dependencies WHERE task_id = $1")
            .bind(id)
            .execute(pool)
            .await?;

        for dep_id in dep_ids {
            sqlx::query(
                "INSERT INTO task_dependencies (task_id, depends_on_task_id) VALUES ($1, $2) ON CONFLICT DO NOTHING"
            )
            .bind(id)
            .bind(dep_id)
            .execute(pool)
            .await?;
        }
    }

    tracing::info!("Task updated: {}", id);
    build_task_response(pool, &task).await
}

pub async fn delete_task(pool: &PgPool, id: &Uuid) -> Result<(), AppError> {
    let result = sqlx::query(
        "UPDATE tasks SET is_active = false, updated_at = NOW() WHERE id = $1 AND is_active = true"
    )
    .bind(id)
    .execute(pool)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("任务不存在".to_string()));
    }

    tracing::info!("Task soft-deleted: {}", id);
    Ok(())
}

async fn build_task_response(pool: &PgPool, task: &Task) -> Result<TaskResponse, AppError> {
    let script_name = if let Some(ref sid) = task.script_id {
        sqlx::query_as::<_, Script>(
            "SELECT * FROM scripts WHERE id = $1"
        )
        .bind(sid)
        .fetch_optional(pool)
        .await?
        .map(|s| s.name)
    } else {
        None
    };

    let deps = sqlx::query_as::<_, TaskDependency>(
        "SELECT * FROM task_dependencies WHERE task_id = $1"
    )
    .bind(&task.id)
    .fetch_all(pool)
    .await?;

    Ok(TaskResponse {
        id: task.id,
        name: task.name.clone(),
        description: task.description.clone(),
        script_id: task.script_id,
        script_name,
        schedule_type: task.schedule_type.clone(),
        cron_expression: task.cron_expression.clone(),
        scheduled_at: task.scheduled_at.map(|dt| dt.to_rfc3339()),
        parameters: task.parameters.clone(),
        status: task.status.clone(),
        priority: task.priority,
        max_retries: task.max_retries,
        timeout_seconds: task.timeout_seconds,
        is_active: task.is_active,
        created_by: task.created_by,
        created_at: task.created_at.to_rfc3339(),
        updated_at: task.updated_at.to_rfc3339(),
        dependencies: deps.iter().map(|d| d.depends_on_task_id).collect(),
    })
}

/// Validate that a cron expression is parseable by tokio-cron-scheduler.
/// The scheduler expects a 6-field expression (sec min hour day month weekday).
fn validate_cron_expression(expr: &str) -> Result<(), AppError> {
    let parts: Vec<&str> = expr.split_whitespace().collect();
    if parts.len() < 6 || parts.len() > 7 {
        return Err(AppError::Validation(format!(
            "Cron 表达式格式错误：需要 6 个字段 (秒 分 时 日 月 周)，收到 {} 个字段",
            parts.len()
        )));
    }
    // Attempt to create a job — this is the most reliable validation
    tokio_cron_scheduler::Job::new(expr, |_uuid, _lock| {})
        .map_err(|e| AppError::Validation(format!("Cron 表达式无效: {}", e)))?;
    Ok(())
}
