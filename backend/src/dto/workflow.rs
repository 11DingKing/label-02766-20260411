// -*- coding: utf-8 -*-
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WorkflowStep {
    /// Execute a single task
    Task { task_id: Uuid },
    /// Execute multiple steps in parallel; wait for all to finish
    Parallel { steps: Vec<WorkflowStep> },
    /// Execute steps sequentially; stop on first failure
    Sequential { steps: Vec<WorkflowStep> },
}

#[derive(Debug, Deserialize, Validate)]
pub struct ExecuteWorkflowRequest {
    #[validate(length(min = 1, max = 200, message = "工作流名称长度为1-200个字符"))]
    pub name: String,
    pub steps: WorkflowStep,
    /// Optional override parameters passed to each task
    pub parameters: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct WorkflowResult {
    pub workflow_name: String,
    pub status: String,
    pub step_results: Vec<StepResult>,
    pub duration_ms: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct StepResult {
    pub task_id: Uuid,
    pub task_name: String,
    pub status: String,
    pub execution_id: Option<Uuid>,
    pub error: Option<String>,
    pub duration_ms: i64,
}
