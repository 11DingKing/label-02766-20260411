// -*- coding: utf-8 -*-
use axum::{
    extract::Request,
    http::header,
    middleware::Next,
    response::Response,
};
use sqlx::PgPool;
use uuid::Uuid;

use crate::config::Config;
use crate::error::AppError;
use crate::services::auth::verify_token;

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: Uuid,
    /// Stored for potential audit-log use; not all handlers read it
    #[allow(dead_code)]
    pub username: String,
    pub role: String,
}

pub async fn auth_middleware(
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let config = req.extensions().get::<Config>().cloned()
        .ok_or_else(|| AppError::Internal("配置未注入".to_string()))?;
    let pool = req.extensions().get::<PgPool>().cloned()
        .ok_or_else(|| AppError::Internal("数据库连接未注入".to_string()))?;

    let auth_header = req.headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AppError::Unauthorized("未提供认证令牌".to_string()))?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| AppError::Unauthorized("令牌格式错误，需要 Bearer <token>".to_string()))?;

    let claims = verify_token(token, &config)?;

    let user_id = claims.user_id.parse::<Uuid>()
        .map_err(|_| AppError::Unauthorized("令牌中的用户ID无效".to_string()))?;

    // Ensure token user still exists and is active.
    // This prevents stale tokens (e.g. deleted users) from triggering FK failures.
    let user_valid = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM users WHERE id = $1 AND is_active = true)"
    )
    .bind(user_id)
    .fetch_one(&pool)
    .await?;
    if !user_valid {
        return Err(AppError::Unauthorized("用户不存在或已被禁用，请重新登录".to_string()));
    }

    let auth_user = AuthUser {
        user_id,
        username: claims.sub,
        role: claims.role,
    };

    req.extensions_mut().insert(auth_user);

    Ok(next.run(req).await)
}

pub async fn admin_middleware(
    req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let auth_user = req.extensions().get::<AuthUser>().cloned()
        .ok_or_else(|| AppError::Unauthorized("未认证".to_string()))?;

    if auth_user.role != "admin" {
        return Err(AppError::Forbidden("需要管理员权限".to_string()));
    }

    Ok(next.run(req).await)
}
