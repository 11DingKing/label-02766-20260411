// -*- coding: utf-8 -*-
use axum::{extract::{Extension, Path, Query}, Json};
use sqlx::PgPool;
use uuid::Uuid;
use validator::Validate;

use crate::config::Config;
use crate::dto::common::*;
use crate::dto::script::*;
use crate::error::AppError;
use crate::middleware::auth::AuthUser;
use crate::services::executor::RhaiExecutor;
use crate::services::script as script_service;

pub async fn list_scripts(
    Extension(pool): Extension<PgPool>,
    Query(params): Query<PageRequest>,
) -> Result<Json<ApiResponse<PageResponse<ScriptResponse>>>, AppError> {
    let result = script_service::list_scripts(&pool, &params).await?;
    Ok(Json(ApiResponse::success(result)))
}

pub async fn get_script(
    Extension(pool): Extension<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<ScriptResponse>>, AppError> {
    let script = script_service::get_script(&pool, &id).await?;
    Ok(Json(ApiResponse::success(script)))
}

pub async fn create_script(
    Extension(pool): Extension<PgPool>,
    Extension(auth_user): Extension<AuthUser>,
    Json(req): Json<CreateScriptRequest>,
) -> Result<Json<ApiResponse<ScriptResponse>>, AppError> {
    req.validate().map_err(|e| AppError::Validation(format!("{}", e)))?;
    let script = script_service::create_script(&pool, &req, &auth_user.user_id).await?;
    Ok(Json(ApiResponse::success_with_message(script, "脚本创建成功")))
}

pub async fn update_script(
    Extension(pool): Extension<PgPool>,
    Extension(auth_user): Extension<AuthUser>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateScriptRequest>,
) -> Result<Json<ApiResponse<ScriptResponse>>, AppError> {
    req.validate().map_err(|e| AppError::Validation(format!("{}", e)))?;
    let script = script_service::update_script(&pool, &id, &req, &auth_user.user_id).await?;
    Ok(Json(ApiResponse::success_with_message(script, "脚本更新成功")))
}

pub async fn delete_script(
    Extension(pool): Extension<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    script_service::delete_script(&pool, &id).await?;
    Ok(Json(ApiResponse::ok_with_message("脚本删除成功")))
}

pub async fn test_script(
    Extension(pool): Extension<PgPool>,
    Extension(config): Extension<Config>,
    Path(id): Path<Uuid>,
    Json(req): Json<TestScriptRequest>,
) -> Result<Json<ApiResponse<TestScriptResponse>>, AppError> {
    // Get the script content - use request content or stored content
    let content = if let Some(ref c) = req.content {
        c.clone()
    } else {
        let script = script_service::get_script(&pool, &id).await?;
        script.content
    };

    let params = req.parameters.unwrap_or(serde_json::json!({}));
    let executor = RhaiExecutor::new(config, pool);
    let result = executor.test_execute(&content, &params).await;

    Ok(Json(ApiResponse::success(result)))
}

pub async fn get_script_versions(
    Extension(pool): Extension<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<Vec<ScriptVersionResponse>>>, AppError> {
    let versions = script_service::get_script_versions(&pool, &id).await?;
    Ok(Json(ApiResponse::success(versions)))
}

pub async fn rollback_script(
    Extension(pool): Extension<PgPool>,
    Extension(auth_user): Extension<AuthUser>,
    Path((id, version)): Path<(Uuid, i32)>,
) -> Result<Json<ApiResponse<ScriptResponse>>, AppError> {
    let script = script_service::rollback_script(&pool, &id, version, &auth_user.user_id).await?;
    let msg = format!("已回滚到版本 {}", version);
    Ok(Json(ApiResponse::success_with_message(script, &msg)))
}
