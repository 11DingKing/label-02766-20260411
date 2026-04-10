// -*- coding: utf-8 -*-
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct ExecutionLogResponse {
    pub id: Uuid,
    pub task_id: Uuid,
    pub task_name: Option<String>,
    pub script_id: Option<Uuid>,
    pub script_name: Option<String>,
    pub script_version: Option<i32>,
    pub status: String,
    pub started_at: String,
    pub completed_at: Option<String>,
    pub duration_ms: Option<i64>,
    pub output: String,
    pub error_message: String,
    pub parameters: serde_json::Value,
    pub triggered_by: Option<Uuid>,
    pub trigger_type: String,
}

#[derive(Debug, Serialize)]
pub struct DashboardStats {
    pub total_tasks: i64,
    pub active_tasks: i64,
    pub total_scripts: i64,
    pub total_executions: i64,
    pub running_executions: i64,
    pub success_rate: f64,
    pub recent_executions: Vec<ExecutionLogResponse>,
}
