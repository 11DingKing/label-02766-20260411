// -*- coding: utf-8 -*-
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateTaskRequest {
    #[validate(length(min = 1, max = 100, message = "任务名称长度为1-100个字符"))]
    pub name: String,
    pub description: Option<String>,
    pub script_id: Option<Uuid>,
    pub schedule_type: Option<String>,
    pub cron_expression: Option<String>,
    pub scheduled_at: Option<String>,
    pub parameters: Option<serde_json::Value>,
    pub priority: Option<i32>,
    pub max_retries: Option<i32>,
    pub timeout_seconds: Option<i32>,
    pub dependency_ids: Option<Vec<Uuid>>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateTaskRequest {
    #[validate(length(min = 1, max = 100, message = "任务名称长度为1-100个字符"))]
    pub name: Option<String>,
    pub description: Option<String>,
    pub script_id: Option<Uuid>,
    pub schedule_type: Option<String>,
    pub cron_expression: Option<String>,
    pub scheduled_at: Option<String>,
    pub parameters: Option<serde_json::Value>,
    pub priority: Option<i32>,
    pub max_retries: Option<i32>,
    pub timeout_seconds: Option<i32>,
    pub is_active: Option<bool>,
    pub dependency_ids: Option<Vec<Uuid>>,
}

#[derive(Debug, Serialize)]
pub struct TaskResponse {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub script_id: Option<Uuid>,
    pub script_name: Option<String>,
    pub schedule_type: String,
    pub cron_expression: String,
    pub scheduled_at: Option<String>,
    pub parameters: serde_json::Value,
    pub status: String,
    pub priority: i32,
    pub max_retries: i32,
    pub timeout_seconds: i32,
    pub is_active: bool,
    pub created_by: Option<Uuid>,
    pub created_at: String,
    pub updated_at: String,
    pub dependencies: Vec<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct ExecuteTaskRequest {
    pub parameters: Option<serde_json::Value>,
}
