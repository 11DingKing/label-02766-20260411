// -*- coding: utf-8 -*-
use axum::{extract::{Extension, Path, Query}, Json};
use sqlx::PgPool;
use uuid::Uuid;
use validator::Validate;

use crate::config::Config;
use crate::dto::common::*;
use crate::dto::task::*;
use crate::error::AppError;
use crate::middleware::auth::AuthUser;
use crate::models::Script;
use crate::services::cancel::CancellationRegistry;
use crate::services::executor::RhaiExecutor;
use crate::services::task as task_service;

pub async fn list_tasks(
    Extension(pool): Extension<PgPool>,
    Query(params): Query<PageRequest>,
) -> Result<Json<ApiResponse<PageResponse<TaskResponse>>>, AppError> {
    let result = task_service::list_tasks(&pool, &params).await?;
    Ok(Json(ApiResponse::success(result)))
}

pub async fn get_task(
    Extension(pool): Extension<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<TaskResponse>>, AppError> {
    let task = task_service::get_task(&pool, &id).await?;
    Ok(Json(ApiResponse::success(task)))
}

pub async fn create_task(
    Extension(pool): Extension<PgPool>,
    Extension(auth_user): Extension<AuthUser>,
    Json(req): Json<CreateTaskRequest>,
) -> Result<Json<ApiResponse<TaskResponse>>, AppError> {
    req.validate().map_err(|e| AppError::Validation(format!("{}", e)))?;
    let task = task_service::create_task(&pool, &req, &auth_user.user_id).await?;
    Ok(Json(ApiResponse::success_with_message(task, "任务创建成功")))
}

pub async fn update_task(
    Extension(pool): Extension<PgPool>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateTaskRequest>,
) -> Result<Json<ApiResponse<TaskResponse>>, AppError> {
    req.validate().map_err(|e| AppError::Validation(format!("{}", e)))?;
    let task = task_service::update_task(&pool, &id, &req).await?;
    Ok(Json(ApiResponse::success_with_message(task, "任务更新成功")))
}

pub async fn delete_task(
    Extension(pool): Extension<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    task_service::delete_task(&pool, &id).await?;
    Ok(Json(ApiResponse::ok_with_message("任务删除成功")))
}

pub async fn execute_task(
    Extension(pool): Extension<PgPool>,
    Extension(config): Extension<Config>,
    Extension(registry): Extension<CancellationRegistry>,
    Extension(auth_user): Extension<AuthUser>,
    Path(id): Path<Uuid>,
    Json(req): Json<ExecuteTaskRequest>,
) -> Result<Json<ApiResponse<crate::dto::execution::ExecutionLogResponse>>, AppError> {
    let task = sqlx::query_as::<_, crate::models::Task>(
        "SELECT * FROM tasks WHERE id = $1 AND is_active = true"
    )
    .bind(&id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound("任务不存在".to_string()))?;

    let script_id = task.script_id
        .ok_or_else(|| AppError::BadRequest("任务未关联脚本，无法执行".to_string()))?;

    let script = sqlx::query_as::<_, Script>(
        "SELECT * FROM scripts WHERE id = $1 AND is_active = true"
    )
    .bind(&script_id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound("关联的脚本不存在".to_string()))?;

    // Merge task parameters with request parameters
    let mut params = task.parameters.clone();
    if let Some(ref extra_params) = req.parameters {
        if let (Some(base), Some(extra)) = (params.as_object_mut(), extra_params.as_object()) {
            for (k, v) in extra {
                base.insert(k.clone(), v.clone());
            }
        }
    }

    let executor = RhaiExecutor::with_registry(config, pool.clone(), registry);

    // Check dependencies before execution
    let deps = sqlx::query_as::<_, crate::models::TaskDependency>(
        "SELECT * FROM task_dependencies WHERE task_id = $1"
    )
    .bind(&id)
    .fetch_all(&pool)
    .await?;

    for dep in &deps {
        let dep_task = sqlx::query_as::<_, crate::models::Task>(
            "SELECT * FROM tasks WHERE id = $1"
        )
        .bind(&dep.depends_on_task_id)
        .fetch_optional(&pool)
        .await?;

        if let Some(dep_task) = dep_task {
            if dep_task.status == "running" {
                return Err(AppError::BadRequest(format!(
                    "依赖任务「{}」正在运行中，请等待完成后再执行", dep_task.name
                )));
            }
            if dep_task.status == "failed" {
                return Err(AppError::BadRequest(format!(
                    "依赖任务「{}」执行失败，请先修复依赖任务", dep_task.name
                )));
            }
            // Block execution if the dependency has never completed successfully
            let (success_count,): (i64,) = sqlx::query_as(
                "SELECT COUNT(*) FROM execution_logs WHERE task_id = $1 AND status = 'completed'"
            )
            .bind(&dep.depends_on_task_id)
            .fetch_one(&pool)
            .await?;
            if success_count == 0 {
                return Err(AppError::BadRequest(format!(
                    "依赖任务「{}」尚未成功执行过，请先执行依赖任务", dep_task.name
                )));
            }
        }
    }

    let log = executor.execute_task(
        &id,
        &script_id,
        &script.content,
        script.version,
        &params,
        Some(auth_user.user_id),
        "manual",
    ).await?;

    Ok(Json(ApiResponse::success(crate::dto::execution::ExecutionLogResponse {
        id: log.id,
        task_id: log.task_id,
        task_name: Some(task.name),
        script_id: log.script_id,
        script_name: Some(script.name),
        script_version: log.script_version,
        status: log.status,
        started_at: log.started_at.to_rfc3339(),
        completed_at: log.completed_at.map(|dt| dt.to_rfc3339()),
        duration_ms: log.duration_ms,
        output: log.output,
        error_message: log.error_message,
        parameters: log.parameters,
        triggered_by: log.triggered_by,
        trigger_type: log.trigger_type,
    })))
}

pub async fn cancel_task(
    Extension(pool): Extension<PgPool>,
    Extension(registry): Extension<CancellationRegistry>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    // Signal the running Rhai engine to stop at the next operation boundary
    let was_running = registry.cancel(&id);
    if was_running {
        tracing::info!("Sent cancellation signal to running task {}", id);
    } else {
        tracing::info!("Task {} was not in the running registry (may have just finished)", id);
    }

    // Update DB state — the executor will also update this once it detects cancellation,
    // but we set it here immediately so the UI reflects the change without delay.
    sqlx::query(
        "UPDATE tasks SET status = 'idle', updated_at = NOW() WHERE id = $1"
    )
    .bind(&id)
    .execute(&pool)
    .await?;

    sqlx::query(
        "UPDATE execution_logs SET status = 'cancelled', completed_at = NOW() \
         WHERE task_id = $1 AND status = 'running'"
    )
    .bind(&id)
    .execute(&pool)
    .await?;

    Ok(Json(ApiResponse::ok_with_message("取消信号已发送")))
}
