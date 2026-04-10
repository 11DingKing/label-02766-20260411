// -*- coding: utf-8 -*-
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::config::Config;
use crate::dto::auth::{LoginRequest, RegisterRequest, TokenResponse, UpdateUserRequest, UserInfo};
use crate::dto::common::{PageRequest, PageResponse};
use crate::error::AppError;
use crate::models::User;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,
    pub user_id: String,
    pub role: String,
    pub exp: usize,
    pub iat: usize,
}

pub async fn login(pool: &PgPool, config: &Config, req: &LoginRequest) -> Result<TokenResponse, AppError> {
    tracing::info!("User login attempt: {}", req.username);

    let user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE username = $1 AND is_active = true"
    )
    .bind(&req.username)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("用户名或密码错误".to_string()))?;

    let valid = bcrypt::verify(&req.password, &user.password_hash)
        .map_err(|_| AppError::Unauthorized("用户名或密码错误".to_string()))?;

    if !valid {
        return Err(AppError::Unauthorized("用户名或密码错误".to_string()));
    }

    let token = generate_token(&user, config)?;

    tracing::info!("User logged in successfully: {}", req.username);

    Ok(TokenResponse {
        token,
        token_type: "Bearer".to_string(),
        expires_in: config.jwt_expiration_hours * 3600,
    })
}

pub async fn register(pool: &PgPool, req: &RegisterRequest) -> Result<UserInfo, AppError> {
    tracing::info!("Registering new user: {}", req.username);

    let password_hash = bcrypt::hash(&req.password, 12)
        .map_err(|e| AppError::Internal(format!("密码加密失败: {}", e)))?;

    let role = req.role.as_deref().unwrap_or("user");
    if role != "admin" && role != "user" {
        return Err(AppError::Validation("角色必须是 admin 或 user".to_string()));
    }

    let user = sqlx::query_as::<_, User>(
        r#"INSERT INTO users (username, password_hash, email, role)
           VALUES ($1, $2, $3, $4)
           RETURNING *"#
    )
    .bind(&req.username)
    .bind(&password_hash)
    .bind(&req.email)
    .bind(role)
    .fetch_one(pool)
    .await?;

    tracing::info!("User registered successfully: {}", req.username);

    Ok(user_to_info(&user))
}

pub async fn get_current_user(pool: &PgPool, user_id: &Uuid) -> Result<UserInfo, AppError> {
    let user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE id = $1"
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("用户不存在".to_string()))?;

    Ok(user_to_info(&user))
}

pub async fn list_users(pool: &PgPool, params: &PageRequest) -> Result<PageResponse<UserInfo>, AppError> {
    let keyword = params.keyword.as_deref().unwrap_or("");
    let like_pattern = format!("%{}%", keyword);

    let total: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM users WHERE username LIKE $1 OR email LIKE $1"
    )
    .bind(&like_pattern)
    .fetch_one(pool)
    .await?;

    let users = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE username LIKE $1 OR email LIKE $1 ORDER BY created_at DESC LIMIT $2 OFFSET $3"
    )
    .bind(&like_pattern)
    .bind(params.limit())
    .bind(params.offset())
    .fetch_all(pool)
    .await?;

    let items: Vec<UserInfo> = users.iter().map(user_to_info).collect();
    let page = params.page.unwrap_or(1);
    let page_size = params.limit();

    Ok(PageResponse::new(items, total.0, page, page_size))
}

pub async fn update_user(pool: &PgPool, user_id: &Uuid, req: &UpdateUserRequest) -> Result<UserInfo, AppError> {
    let mut user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE id = $1"
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("用户不存在".to_string()))?;

    if let Some(ref email) = req.email {
        user.email = Some(email.clone());
    }
    if let Some(ref role) = req.role {
        if role != "admin" && role != "user" {
            return Err(AppError::Validation("角色必须是 admin 或 user".to_string()));
        }
        user.role = role.clone();
    }
    if let Some(is_active) = req.is_active {
        user.is_active = is_active;
    }

    let password_hash = if let Some(ref password) = req.password {
        Some(bcrypt::hash(password, 12)?)
    } else {
        None
    };

    let updated = sqlx::query_as::<_, User>(
        r#"UPDATE users SET
            email = COALESCE($1, email),
            role = COALESCE($2, role),
            is_active = COALESCE($3, is_active),
            password_hash = COALESCE($4, password_hash),
            updated_at = NOW()
           WHERE id = $5
           RETURNING *"#
    )
    .bind(&user.email)
    .bind(&user.role)
    .bind(Some(user.is_active))
    .bind(&password_hash)
    .bind(user_id)
    .fetch_one(pool)
    .await?;

    tracing::info!("User updated: {}", updated.username);
    Ok(user_to_info(&updated))
}

pub async fn delete_user(pool: &PgPool, user_id: &Uuid) -> Result<(), AppError> {
    let result = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user_id)
        .execute(pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("用户不存在".to_string()));
    }

    tracing::info!("User deleted: {}", user_id);
    Ok(())
}

pub fn generate_token(user: &User, config: &Config) -> Result<String, AppError> {
    let now = Utc::now();
    let exp = now + Duration::hours(config.jwt_expiration_hours);

    let claims = Claims {
        sub: user.username.clone(),
        user_id: user.id.to_string(),
        role: user.role.clone(),
        exp: exp.timestamp() as usize,
        iat: now.timestamp() as usize,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.jwt_secret.as_bytes()),
    )?;

    Ok(token)
}

pub fn verify_token(token: &str, config: &Config) -> Result<Claims, AppError> {
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(config.jwt_secret.as_bytes()),
        &Validation::default(),
    )?;

    Ok(token_data.claims)
}

fn user_to_info(user: &User) -> UserInfo {
    UserInfo {
        id: user.id,
        username: user.username.clone(),
        email: user.email.clone(),
        role: user.role.clone(),
        is_active: user.is_active,
    }
}
