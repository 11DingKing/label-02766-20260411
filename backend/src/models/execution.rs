// -*- coding: utf-8 -*-
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ExecutionLog {
    pub id: Uuid,
    pub task_id: Uuid,
    pub script_id: Option<Uuid>,
    pub script_version: Option<i32>,
    pub status: String,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub duration_ms: Option<i64>,
    pub output: String,
    pub error_message: String,
    pub parameters: serde_json::Value,
    pub triggered_by: Option<Uuid>,
    pub trigger_type: String,
}
