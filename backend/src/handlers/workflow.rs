// -*- coding: utf-8 -*-
use axum::{extract::Extension, Json};
use sqlx::PgPool;
use validator::Validate;

use crate::config::Config;
use crate::dto::common::ApiResponse;
use crate::dto::workflow::*;
use crate::error::AppError;
use crate::middleware::auth::AuthUser;
use crate::services::cancel::CancellationRegistry;
use crate::services::executor::RhaiExecutor;

pub async fn execute_workflow(
    Extension(pool): Extension<PgPool>,
    Extension(config): Extension<Config>,
    Extension(registry): Extension<CancellationRegistry>,
    Extension(auth_user): Extension<AuthUser>,
    Json(req): Json<ExecuteWorkflowRequest>,
) -> Result<Json<ApiResponse<WorkflowResult>>, AppError> {
    req.validate().map_err(|e| AppError::Validation(format!("{}", e)))?;

    tracing::info!("Starting workflow '{}' by user {}", req.name, auth_user.user_id);
    let start = std::time::Instant::now();

    let executor = RhaiExecutor::with_registry(config, pool.clone(), registry.clone());
    let params = req.parameters.as_ref().cloned().unwrap_or(serde_json::json!({}));

    let step_results = execute_step(&pool, &executor, &registry, &req.steps, &params, auth_user.user_id).await?;

    let all_ok = step_results.iter().all(|r| r.status == "completed");

    let result = WorkflowResult {
        workflow_name: req.name,
        status: if all_ok { "completed".into() } else { "partial_failure".into() },
        step_results,
        duration_ms: start.elapsed().as_millis() as i64,
    };

    Ok(Json(ApiResponse::success(result)))
}

#[async_recursion::async_recursion]
async fn execute_step(
    pool: &PgPool,
    executor: &RhaiExecutor,
    registry: &CancellationRegistry,
    step: &WorkflowStep,
    params: &serde_json::Value,
    user_id: uuid::Uuid,
) -> Result<Vec<StepResult>, AppError> {
    match step {
        WorkflowStep::Task { task_id } => {
            let result = run_single_task(pool, executor, task_id, params, user_id).await;
            Ok(vec![result])
        }
        WorkflowStep::Parallel { steps } => {
            let mut handles = Vec::new();
            for s in steps {
                let pool_clone = pool.clone();
                let executor_clone = RhaiExecutor::with_registry(executor.config().clone(), pool.clone(), registry.clone());
                let registry_clone = registry.clone();
                let step_clone = s.clone();
                let params_clone = params.clone();
                handles.push(tokio::spawn(async move {
                    execute_step(&pool_clone, &executor_clone, &registry_clone, &step_clone, &params_clone, user_id).await
                }));
            }
            let mut all_results = Vec::new();
            for h in handles {
                match h.await {
                    Ok(Ok(results)) => all_results.extend(results),
                    Ok(Err(e)) => {
                        all_results.push(StepResult {
                            task_id: uuid::Uuid::nil(),
                            task_name: "unknown".into(),
                            status: "failed".into(),
                            execution_id: None,
                            error: Some(format!("{}", e)),
                            duration_ms: 0,
                        });
                    }
                    Err(e) => {
                        all_results.push(StepResult {
                            task_id: uuid::Uuid::nil(),
                            task_name: "unknown".into(),
                            status: "failed".into(),
                            execution_id: None,
                            error: Some(format!("任务线程崩溃: {}", e)),
                            duration_ms: 0,
                        });
                    }
                }
            }
            Ok(all_results)
        }
        WorkflowStep::Sequential { steps } => {
            let mut all_results = Vec::new();
            for s in steps {
                let results = execute_step(pool, executor, registry, s, params, user_id).await?;
                let has_failure = results.iter().any(|r| r.status == "failed");
                all_results.extend(results);
                if has_failure {
                    break;
                }
            }
            Ok(all_results)
        }
    }
}

async fn run_single_task(
    pool: &PgPool,
    executor: &RhaiExecutor,
    task_id: &uuid::Uuid,
    params: &serde_json::Value,
    user_id: uuid::Uuid,
) -> StepResult {
    let start = std::time::Instant::now();

    let task = match sqlx::query_as::<_, crate::models::Task>(
        "SELECT * FROM tasks WHERE id = $1 AND is_active = true",
    )
    .bind(task_id)
    .fetch_optional(pool)
    .await
    {
        Ok(Some(t)) => t,
        Ok(None) => {
            return StepResult {
                task_id: *task_id,
                task_name: "unknown".into(),
                status: "failed".into(),
                execution_id: None,
                error: Some("任务不存在".into()),
                duration_ms: start.elapsed().as_millis() as i64,
            };
        }
        Err(e) => {
            return StepResult {
                task_id: *task_id,
                task_name: "unknown".into(),
                status: "failed".into(),
                execution_id: None,
                error: Some(format!("数据库错误: {}", e)),
                duration_ms: start.elapsed().as_millis() as i64,
            };
        }
    };

    let script_id = match task.script_id {
        Some(sid) => sid,
        None => {
            return StepResult {
                task_id: *task_id,
                task_name: task.name,
                status: "failed".into(),
                execution_id: None,
                error: Some("任务未绑定脚本".into()),
                duration_ms: start.elapsed().as_millis() as i64,
            };
        }
    };

    let script = match sqlx::query_as::<_, crate::models::Script>(
        "SELECT * FROM scripts WHERE id = $1 AND is_active = true",
    )
    .bind(&script_id)
    .fetch_optional(pool)
    .await
    {
        Ok(Some(s)) => s,
        Ok(None) => {
            return StepResult {
                task_id: *task_id,
                task_name: task.name,
                status: "failed".into(),
                execution_id: None,
                error: Some("关联脚本不存在".into()),
                duration_ms: start.elapsed().as_millis() as i64,
            };
        }
        Err(e) => {
            return StepResult {
                task_id: *task_id,
                task_name: task.name,
                status: "failed".into(),
                execution_id: None,
                error: Some(format!("数据库错误: {}", e)),
                duration_ms: start.elapsed().as_millis() as i64,
            };
        }
    };

    let merged_params = merge_params(&task.parameters, params);

    match executor
        .execute_task(task_id, &script_id, &script.content, script.version, &merged_params, Some(user_id), "workflow")
        .await
    {
        Ok(log) => StepResult {
            task_id: *task_id,
            task_name: task.name,
            status: log.status,
            execution_id: Some(log.id),
            error: if log.error_message.is_empty() { None } else { Some(log.error_message) },
            duration_ms: start.elapsed().as_millis() as i64,
        },
        Err(e) => StepResult {
            task_id: *task_id,
            task_name: task.name,
            status: "failed".into(),
            execution_id: None,
            error: Some(format!("{}", e)),
            duration_ms: start.elapsed().as_millis() as i64,
        },
    }
}

fn merge_params(task_params: &serde_json::Value, override_params: &serde_json::Value) -> serde_json::Value {
    let mut base = task_params.clone();
    if let (Some(base_obj), Some(over_obj)) = (base.as_object_mut(), override_params.as_object()) {
        for (k, v) in over_obj {
            base_obj.insert(k.clone(), v.clone());
        }
    }
    base
}
