// -*- coding: utf-8 -*-
use axum::{extract::Extension, Json};
use sqlx::PgPool;

use crate::dto::common::*;
use crate::dto::execution::*;
use crate::error::AppError;
use crate::models::ExecutionLog;

pub async fn get_stats(
    Extension(pool): Extension<PgPool>,
) -> Result<Json<ApiResponse<DashboardStats>>, AppError> {
    let (total_tasks,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM tasks WHERE is_active = true"
    )
    .fetch_one(&pool)
    .await?;

    let (active_tasks,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM tasks WHERE is_active = true AND status IN ('running', 'idle')"
    )
    .fetch_one(&pool)
    .await?;

    let (total_scripts,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM scripts WHERE is_active = true"
    )
    .fetch_one(&pool)
    .await?;

    let (total_executions,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM execution_logs"
    )
    .fetch_one(&pool)
    .await?;

    let (running_executions,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM execution_logs WHERE status = 'running'"
    )
    .fetch_one(&pool)
    .await?;

    let (successful,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM execution_logs WHERE status = 'completed'"
    )
    .fetch_one(&pool)
    .await?;

    let success_rate = if total_executions > 0 {
        (successful as f64 / total_executions as f64) * 100.0
    } else {
        0.0
    };

    // Recent 10 executions
    let recent_logs = sqlx::query_as::<_, ExecutionLog>(
        "SELECT * FROM execution_logs ORDER BY started_at DESC LIMIT 10"
    )
    .fetch_all(&pool)
    .await?;

    let mut recent_executions = Vec::new();
    for log in &recent_logs {
        let task_name: Option<String> = sqlx::query_scalar(
            "SELECT name FROM tasks WHERE id = $1"
        )
        .bind(&log.task_id)
        .fetch_optional(&pool)
        .await?;

        let script_name: Option<String> = if let Some(ref sid) = log.script_id {
            sqlx::query_scalar("SELECT name FROM scripts WHERE id = $1")
                .bind(sid)
                .fetch_optional(&pool)
                .await?
        } else {
            None
        };

        recent_executions.push(ExecutionLogResponse {
            id: log.id,
            task_id: log.task_id,
            task_name,
            script_id: log.script_id,
            script_name,
            script_version: log.script_version,
            status: log.status.clone(),
            started_at: log.started_at.to_rfc3339(),
            completed_at: log.completed_at.map(|dt| dt.to_rfc3339()),
            duration_ms: log.duration_ms,
            output: log.output.clone(),
            error_message: log.error_message.clone(),
            parameters: log.parameters.clone(),
            triggered_by: log.triggered_by,
            trigger_type: log.trigger_type.clone(),
        });
    }

    Ok(Json(ApiResponse::success(DashboardStats {
        total_tasks,
        active_tasks,
        total_scripts,
        total_executions,
        running_executions,
        success_rate,
        recent_executions,
    })))
}
