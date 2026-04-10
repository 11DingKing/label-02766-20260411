// -*- coding: utf-8 -*-
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateScriptRequest {
    #[validate(length(min = 1, max = 100, message = "脚本名称长度为1-100个字符"))]
    pub name: String,
    pub description: Option<String>,
    #[validate(length(min = 1, message = "脚本内容不能为空"))]
    pub content: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateScriptRequest {
    #[validate(length(min = 1, max = 100, message = "脚本名称长度为1-100个字符"))]
    pub name: Option<String>,
    pub description: Option<String>,
    pub content: Option<String>,
    pub change_note: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ScriptResponse {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub content: String,
    pub version: i32,
    pub is_active: bool,
    pub created_by: Option<Uuid>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
pub struct ScriptVersionResponse {
    pub id: Uuid,
    pub script_id: Uuid,
    pub version: i32,
    pub content: String,
    pub change_note: String,
    pub created_by: Option<Uuid>,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct TestScriptRequest {
    pub content: Option<String>,
    pub parameters: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct TestScriptResponse {
    pub success: bool,
    pub output: String,
    pub error: Option<String>,
    pub duration_ms: i64,
}
