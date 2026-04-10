// -*- coding: utf-8 -*-
use axum::{extract::{Extension, Path, Query}, Json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::dto::common::*;
use crate::dto::execution::*;
use crate::error::AppError;
use crate::models::ExecutionLog;

pub async fn list_executions(
    Extension(pool): Extension<PgPool>,
    Query(params): Query<PageRequest>,
) -> Result<Json<ApiResponse<PageResponse<ExecutionLogResponse>>>, AppError> {
    let keyword = params.keyword.as_deref().unwrap_or("");
    let status_filter = params.status.as_deref().unwrap_or("");

    let (total,): (i64,) = if status_filter.is_empty() {
        sqlx::query_as(
            r#"SELECT COUNT(*) FROM execution_logs el
               LEFT JOIN tasks t ON el.task_id = t.id
               WHERE ($1 = '' OR t.name LIKE '%' || $1 || '%')"#
        )
        .bind(keyword)
        .fetch_one(&pool)
        .await?
    } else {
        sqlx::query_as(
            r#"SELECT COUNT(*) FROM execution_logs el
               LEFT JOIN tasks t ON el.task_id = t.id
               WHERE el.status = $1 AND ($2 = '' OR t.name LIKE '%' || $2 || '%')"#
        )
        .bind(status_filter)
        .bind(keyword)
        .fetch_one(&pool)
        .await?
    };

    let logs = if status_filter.is_empty() {
        sqlx::query_as::<_, ExecutionLog>(
            r#"SELECT el.* FROM execution_logs el
               LEFT JOIN tasks t ON el.task_id = t.id
               WHERE ($1 = '' OR t.name LIKE '%' || $1 || '%')
               ORDER BY el.started_at DESC LIMIT $2 OFFSET $3"#
        )
        .bind(keyword)
        .bind(params.limit())
        .bind(params.offset())
        .fetch_all(&pool)
        .await?
    } else {
        sqlx::query_as::<_, ExecutionLog>(
            r#"SELECT el.* FROM execution_logs el
               LEFT JOIN tasks t ON el.task_id = t.id
               WHERE el.status = $1 AND ($2 = '' OR t.name LIKE '%' || $2 || '%')
               ORDER BY el.started_at DESC LIMIT $3 OFFSET $4"#
        )
        .bind(status_filter)
        .bind(keyword)
        .bind(params.limit())
        .bind(params.offset())
        .fetch_all(&pool)
        .await?
    };

    let mut items = Vec::new();
    for log in &logs {
        items.push(build_execution_response(&pool, log).await?);
    }

    Ok(Json(ApiResponse::success(PageResponse::new(items, total, params.page.unwrap_or(1), params.limit()))))
}

pub async fn get_execution(
    Extension(pool): Extension<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<ExecutionLogResponse>>, AppError> {
    let log = sqlx::query_as::<_, ExecutionLog>(
        "SELECT * FROM execution_logs WHERE id = $1"
    )
    .bind(&id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound("执行记录不存在".to_string()))?;

    let response = build_execution_response(&pool, &log).await?;
    Ok(Json(ApiResponse::success(response)))
}

async fn build_execution_response(pool: &PgPool, log: &ExecutionLog) -> Result<ExecutionLogResponse, AppError> {
    let task_name: Option<String> = sqlx::query_scalar(
        "SELECT name FROM tasks WHERE id = $1"
    )
    .bind(&log.task_id)
    .fetch_optional(pool)
    .await?;

    let script_name: Option<String> = if let Some(ref sid) = log.script_id {
        sqlx::query_scalar(
            "SELECT name FROM scripts WHERE id = $1"
        )
        .bind(sid)
        .fetch_optional(pool)
        .await?
    } else {
        None
    };

    Ok(ExecutionLogResponse {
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
    })
}
