// -*- coding: utf-8 -*-
use sqlx::PgPool;
use uuid::Uuid;

use crate::dto::common::{PageRequest, PageResponse};
use crate::dto::script::*;
use crate::error::AppError;
use crate::models::{Script, ScriptVersion};

pub async fn list_scripts(pool: &PgPool, params: &PageRequest) -> Result<PageResponse<ScriptResponse>, AppError> {
    let keyword = params.keyword.as_deref().unwrap_or("");
    let like_pattern = format!("%{}%", keyword);

    let total: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM scripts WHERE is_active = true AND (name LIKE $1 OR description LIKE $1)"
    )
    .bind(&like_pattern)
    .fetch_one(pool)
    .await?;

    let scripts = sqlx::query_as::<_, Script>(
        "SELECT * FROM scripts WHERE is_active = true AND (name LIKE $1 OR description LIKE $1) ORDER BY updated_at DESC LIMIT $2 OFFSET $3"
    )
    .bind(&like_pattern)
    .bind(params.limit())
    .bind(params.offset())
    .fetch_all(pool)
    .await?;

    let items: Vec<ScriptResponse> = scripts.iter().map(script_to_response).collect();
    Ok(PageResponse::new(items, total.0, params.page.unwrap_or(1), params.limit()))
}

pub async fn get_script(pool: &PgPool, id: &Uuid) -> Result<ScriptResponse, AppError> {
    let script = sqlx::query_as::<_, Script>(
        "SELECT * FROM scripts WHERE id = $1 AND is_active = true"
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("脚本不存在".to_string()))?;

    Ok(script_to_response(&script))
}

pub async fn create_script(pool: &PgPool, req: &CreateScriptRequest, user_id: &Uuid) -> Result<ScriptResponse, AppError> {
    tracing::info!("Creating script: {}", req.name);

    let script = sqlx::query_as::<_, Script>(
        r#"INSERT INTO scripts (name, description, content, version, created_by)
           VALUES ($1, $2, $3, 1, $4)
           RETURNING *"#
    )
    .bind(&req.name)
    .bind(req.description.as_deref().unwrap_or(""))
    .bind(&req.content)
    .bind(user_id)
    .fetch_one(pool)
    .await?;

    // Create initial version record
    sqlx::query(
        r#"INSERT INTO script_versions (script_id, version, content, change_note, created_by)
           VALUES ($1, 1, $2, '初始版本', $3)"#
    )
    .bind(&script.id)
    .bind(&req.content)
    .bind(user_id)
    .execute(pool)
    .await?;

    tracing::info!("Script created: {} ({})", req.name, script.id);
    Ok(script_to_response(&script))
}

pub async fn update_script(pool: &PgPool, id: &Uuid, req: &UpdateScriptRequest, user_id: &Uuid) -> Result<ScriptResponse, AppError> {
    let existing = sqlx::query_as::<_, Script>(
        "SELECT * FROM scripts WHERE id = $1 AND is_active = true"
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("脚本不存在".to_string()))?;

    let new_version = if req.content.is_some() {
        existing.version + 1
    } else {
        existing.version
    };

    let script = sqlx::query_as::<_, Script>(
        r#"UPDATE scripts SET
            name = COALESCE($1, name),
            description = COALESCE($2, description),
            content = COALESCE($3, content),
            version = $4,
            updated_at = NOW()
           WHERE id = $5
           RETURNING *"#
    )
    .bind(&req.name)
    .bind(&req.description)
    .bind(&req.content)
    .bind(new_version)
    .bind(id)
    .fetch_one(pool)
    .await?;

    // If content changed, create version record
    if let Some(ref content) = req.content {
        let change_note = req.change_note.as_deref().unwrap_or("更新脚本内容");
        sqlx::query(
            r#"INSERT INTO script_versions (script_id, version, content, change_note, created_by)
               VALUES ($1, $2, $3, $4, $5)"#
        )
        .bind(id)
        .bind(new_version)
        .bind(content)
        .bind(change_note)
        .bind(user_id)
        .execute(pool)
        .await?;

        tracing::info!("Script version {} created for: {}", new_version, script.name);
    }

    Ok(script_to_response(&script))
}

pub async fn delete_script(pool: &PgPool, id: &Uuid) -> Result<(), AppError> {
    let result = sqlx::query(
        "UPDATE scripts SET is_active = false, updated_at = NOW() WHERE id = $1 AND is_active = true"
    )
    .bind(id)
    .execute(pool)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("脚本不存在".to_string()));
    }

    tracing::info!("Script soft-deleted: {}", id);
    Ok(())
}

pub async fn get_script_versions(pool: &PgPool, script_id: &Uuid) -> Result<Vec<ScriptVersionResponse>, AppError> {
    // Verify script exists
    let _ = sqlx::query_as::<_, Script>(
        "SELECT * FROM scripts WHERE id = $1"
    )
    .bind(script_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("脚本不存在".to_string()))?;

    let versions = sqlx::query_as::<_, ScriptVersion>(
        "SELECT * FROM script_versions WHERE script_id = $1 ORDER BY version DESC"
    )
    .bind(script_id)
    .fetch_all(pool)
    .await?;

    Ok(versions.iter().map(version_to_response).collect())
}

pub async fn rollback_script(pool: &PgPool, script_id: &Uuid, target_version: i32, user_id: &Uuid) -> Result<ScriptResponse, AppError> {
    let version_record = sqlx::query_as::<_, ScriptVersion>(
        "SELECT * FROM script_versions WHERE script_id = $1 AND version = $2"
    )
    .bind(script_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("版本 {} 不存在", target_version)))?;

    let existing = sqlx::query_as::<_, Script>(
        "SELECT * FROM scripts WHERE id = $1 AND is_active = true"
    )
    .bind(script_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("脚本不存在".to_string()))?;

    let new_version = existing.version + 1;

    let script = sqlx::query_as::<_, Script>(
        r#"UPDATE scripts SET
            content = $1,
            version = $2,
            updated_at = NOW()
           WHERE id = $3
           RETURNING *"#
    )
    .bind(&version_record.content)
    .bind(new_version)
    .bind(script_id)
    .fetch_one(pool)
    .await?;

    // Create rollback version record
    sqlx::query(
        r#"INSERT INTO script_versions (script_id, version, content, change_note, created_by)
           VALUES ($1, $2, $3, $4, $5)"#
    )
    .bind(script_id)
    .bind(new_version)
    .bind(&version_record.content)
    .bind(format!("回滚到版本 {}", target_version))
    .bind(user_id)
    .execute(pool)
    .await?;

    tracing::info!("Script {} rolled back to version {}", script_id, target_version);
    Ok(script_to_response(&script))
}

fn script_to_response(script: &Script) -> ScriptResponse {
    ScriptResponse {
        id: script.id,
        name: script.name.clone(),
        description: script.description.clone(),
        content: script.content.clone(),
        version: script.version,
        is_active: script.is_active,
        created_by: script.created_by,
        created_at: script.created_at.to_rfc3339(),
        updated_at: script.updated_at.to_rfc3339(),
    }
}

fn version_to_response(v: &ScriptVersion) -> ScriptVersionResponse {
    ScriptVersionResponse {
        id: v.id,
        script_id: v.script_id,
        version: v.version,
        content: v.content.clone(),
        change_note: v.change_note.clone(),
        created_by: v.created_by,
        created_at: v.created_at.to_rfc3339(),
    }
}
