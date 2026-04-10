// -*- coding: utf-8 -*-
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Task {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub script_id: Option<Uuid>,
    pub schedule_type: String,
    pub cron_expression: String,
    pub scheduled_at: Option<DateTime<Utc>>,
    pub parameters: serde_json::Value,
    pub status: String,
    pub priority: i32,
    pub max_retries: i32,
    pub timeout_seconds: i32,
    pub is_active: bool,
    pub created_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct TaskDependency {
    pub id: Uuid,
    pub task_id: Uuid,
    pub depends_on_task_id: Uuid,
}
