// -*- coding: utf-8 -*-
use axum::{extract::Extension, Json};
use sqlx::PgPool;
use validator::Validate;

use crate::config::Config;
use crate::dto::auth::*;
use crate::dto::common::*;
use crate::error::AppError;
use crate::middleware::auth::AuthUser;
use crate::services::auth as auth_service;

pub async fn login(
    Extension(pool): Extension<PgPool>,
    Extension(config): Extension<Config>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<ApiResponse<TokenResponse>>, AppError> {
    req.validate().map_err(|e| AppError::Validation(format!("{}", e)))?;
    let token = auth_service::login(&pool, &config, &req).await?;
    Ok(Json(ApiResponse::success(token)))
}

pub async fn register(
    Extension(pool): Extension<PgPool>,
    Extension(auth_user): Extension<AuthUser>,
    Json(req): Json<RegisterRequest>,
) -> Result<Json<ApiResponse<UserInfo>>, AppError> {
    if auth_user.role != "admin" {
        return Err(AppError::Forbidden("仅管理员可创建用户".to_string()));
    }
    req.validate().map_err(|e| AppError::Validation(format!("{}", e)))?;
    let user = auth_service::register(&pool, &req).await?;
    Ok(Json(ApiResponse::success_with_message(user, "用户创建成功")))
}

pub async fn get_me(
    Extension(pool): Extension<PgPool>,
    Extension(auth_user): Extension<AuthUser>,
) -> Result<Json<ApiResponse<UserInfo>>, AppError> {
    let user = auth_service::get_current_user(&pool, &auth_user.user_id).await?;
    Ok(Json(ApiResponse::success(user)))
}

pub async fn list_users(
    Extension(pool): Extension<PgPool>,
    axum::extract::Query(params): axum::extract::Query<PageRequest>,
) -> Result<Json<ApiResponse<PageResponse<UserInfo>>>, AppError> {
    let result = auth_service::list_users(&pool, &params).await?;
    Ok(Json(ApiResponse::success(result)))
}

pub async fn update_user(
    Extension(pool): Extension<PgPool>,
    axum::extract::Path(user_id): axum::extract::Path<uuid::Uuid>,
    Json(req): Json<UpdateUserRequest>,
) -> Result<Json<ApiResponse<UserInfo>>, AppError> {
    req.validate().map_err(|e| AppError::Validation(format!("{}", e)))?;
    let user = auth_service::update_user(&pool, &user_id, &req).await?;
    Ok(Json(ApiResponse::success_with_message(user, "用户更新成功")))
}

pub async fn delete_user(
    Extension(pool): Extension<PgPool>,
    axum::extract::Path(user_id): axum::extract::Path<uuid::Uuid>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    auth_service::delete_user(&pool, &user_id).await?;
    Ok(Json(ApiResponse::ok_with_message("用户删除成功")))
}
