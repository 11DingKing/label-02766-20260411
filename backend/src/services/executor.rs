// -*- coding: utf-8 -*-
use rhai::{Engine, Scope, Dynamic, EvalAltResult, Position};
use sqlx::PgPool;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use uuid::Uuid;
use chrono::Utc;

use crate::config::Config;
use crate::dto::script::{TestScriptResponse};
use crate::error::AppError;
use crate::models::ExecutionLog;
use crate::services::cancel::{CancellationRegistry, CancelFlag};

/// RhaiForge Script Execution Engine
/// Provides sandboxed Rhai script execution with custom functions and modules
pub struct RhaiExecutor {
    config: Config,
    pool: PgPool,
    registry: Option<CancellationRegistry>,
}

impl RhaiExecutor {
    pub fn new(config: Config, pool: PgPool) -> Self {
        Self { config, pool, registry: None }
    }

    pub fn with_registry(config: Config, pool: PgPool, registry: CancellationRegistry) -> Self {
        Self { config, pool, registry: Some(registry) }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }
}

impl RhaiExecutor {
    /// Create a new sandboxed Rhai engine with custom functions.
    /// Optionally accepts a cancel flag that will halt the script via on_progress.
    fn create_engine(&self, cancel_flag: Option<CancelFlag>) -> Engine {
        let mut engine = Engine::new();

        // Set operation limits for sandboxing
        engine.set_max_operations(self.config.rhai_max_operations);
        engine.set_max_expr_depths(64, 64);

        // Wire up cancellation: on_progress is called every N operations.
        // When the cancel flag is set, return Some to halt execution.
        if let Some(flag) = cancel_flag {
            engine.on_progress(move |_ops| {
                if flag.load(Ordering::Relaxed) {
                    Some(Dynamic::from("任务已被取消"))
                } else {
                    None
                }
            });
        }
        engine.set_max_string_size(1_000_000);
        engine.set_max_array_size(10_000);
        engine.set_max_map_size(10_000);

        // Register custom functions for task operations
        engine.register_fn("log_info", |msg: &str| {
            tracing::info!("[Rhai Script] {}", msg);
        });

        engine.register_fn("log_warn", |msg: &str| {
            tracing::warn!("[Rhai Script] {}", msg);
        });

        engine.register_fn("log_error", |msg: &str| {
            tracing::error!("[Rhai Script] {}", msg);
        });

        engine.register_fn("log_debug", |msg: &str| {
            tracing::debug!("[Rhai Script] {}", msg);
        });

        // String utilities (str_ prefixed for consistency)
        engine.register_fn("str_upper", |s: &str| -> String {
            s.to_uppercase()
        });

        engine.register_fn("str_lower", |s: &str| -> String {
            s.to_lowercase()
        });

        engine.register_fn("str_trim", |s: &str| -> String {
            s.trim().to_string()
        });

        engine.register_fn("str_contains", |s: &str, pattern: &str| -> bool {
            s.contains(pattern)
        });

        engine.register_fn("str_replace", |s: &str, from: &str, to: &str| -> String {
            s.replace(from, to)
        });

        engine.register_fn("str_split", |s: &str, sep: &str| -> rhai::Array {
            s.split(sep).map(|part| Dynamic::from(part.to_string())).collect()
        });

        // Legacy aliases for backward compatibility
        engine.register_fn("to_upper", |s: &str| -> String { s.to_uppercase() });
        engine.register_fn("to_lower", |s: &str| -> String { s.to_lowercase() });
        engine.register_fn("trim", |s: &str| -> String { s.trim().to_string() });
        engine.register_fn("contains_text", |s: &str, p: &str| -> bool { s.contains(p) });

        // Math utilities (math_ prefixed)
        engine.register_fn("math_abs", |val: i64| -> i64 { val.abs() });
        engine.register_fn("math_max", |a: i64, b: i64| -> i64 { a.max(b) });
        engine.register_fn("math_min", |a: i64, b: i64| -> i64 { a.min(b) });
        engine.register_fn("math_round", |val: f64| -> f64 { val.round() });

        // Legacy aliases
        engine.register_fn("clamp", |val: i64, min: i64, max: i64| -> i64 {
            val.max(min).min(max)
        });
        engine.register_fn("abs", |val: i64| -> i64 { val.abs() });

        // Date/time utilities
        engine.register_fn("now_timestamp", || -> i64 {
            Utc::now().timestamp()
        });

        engine.register_fn("now_datetime", || -> String {
            Utc::now().format("%Y-%m-%d %H:%M:%S").to_string()
        });

        engine.register_fn("now_string", || -> String {
            Utc::now().to_rfc3339()
        });

        engine.register_fn("format_timestamp", |ts: i64| -> String {
            chrono::DateTime::from_timestamp(ts, 0)
                .map(|dt: chrono::DateTime<chrono::Utc>| dt.format("%Y-%m-%d %H:%M:%S").to_string())
                .unwrap_or_else(|| "invalid timestamp".to_string())
        });

        // JSON utilities — both names share the same implementation
        engine.register_fn("json_stringify", rhai_map_to_json_string);
        engine.register_fn("to_json_string", rhai_map_to_json_string);

        // UUID generation
        engine.register_fn("gen_uuid", || -> String {
            Uuid::new_v4().to_string()
        });

        // Environment variable access — only vars prefixed with RHAI_ are exposed to
        // prevent scripts from leaking sensitive values like DATABASE_URL or JWT_SECRET.
        engine.register_fn("env_get", |key: &str| -> String {
            if key.starts_with("RHAI_") {
                std::env::var(key).unwrap_or_default()
            } else {
                String::new()
            }
        });

        // Sleep function (bounded to 5 seconds).
        // Safe to use std::thread::sleep here because this closure only runs inside
        // a spawn_blocking context (see test_execute / execute_task).
        engine.register_fn("sleep_ms", |ms: i64| {
            let clamped = ms.max(0).min(5000) as u64;
            std::thread::sleep(std::time::Duration::from_millis(clamped));
        });

        engine
    }

    /// Test execute a script without persisting results.
    ///
    /// Rhai's `eval_with_scope` is synchronous and CPU-bound. Running it directly on a
    /// Tokio worker thread would starve other async tasks. We therefore offload execution
    /// to the blocking thread pool via `spawn_blocking`.
    pub async fn test_execute(&self, script_content: &str, parameters: &serde_json::Value) -> TestScriptResponse {
        let engine = self.create_engine(None);
        self.run_script_with_engine(engine, script_content, parameters).await
    }

    /// Execute a task's script and persist results
    pub async fn execute_task(
        &self,
        task_id: &Uuid,
        script_id: &Uuid,
        script_content: &str,
        script_version: i32,
        parameters: &serde_json::Value,
        triggered_by: Option<Uuid>,
        trigger_type: &str,
    ) -> Result<ExecutionLog, AppError> {
        let effective_triggered_by = self.resolve_valid_triggered_by(triggered_by).await?;

        // Create execution log record
        let log = sqlx::query_as::<_, ExecutionLog>(
            r#"INSERT INTO execution_logs (task_id, script_id, script_version, status, parameters, triggered_by, trigger_type)
               VALUES ($1, $2, $3, 'running', $4, $5, $6)
               RETURNING *"#
        )
        .bind(task_id)
        .bind(script_id)
        .bind(script_version)
        .bind(parameters)
        .bind(effective_triggered_by)
        .bind(trigger_type)
        .fetch_one(&self.pool)
        .await?;

        // Update task status to running
        sqlx::query("UPDATE tasks SET status = 'running', updated_at = NOW() WHERE id = $1")
            .bind(task_id)
            .execute(&self.pool)
            .await?;

        tracing::info!("Executing task {} with script {} v{}", task_id, script_id, script_version);

        // Register cancel flag and build engine with cancellation support
        let cancel_flag = self.registry.as_ref().map(|r| r.register(*task_id));
        let engine = self.create_engine(cancel_flag);

        // Execute the script using this engine
        let test_result = self.run_script_with_engine(engine, script_content, parameters).await;

        // Update execution log with results
        let (status, output, error_message) = if test_result.success {
            ("completed", test_result.output, String::new())
        } else {
            let err = test_result.error.unwrap_or_default();
            let st = if err == "任务已被取消" { "cancelled" } else { "failed" };
            (st, test_result.output, err)
        };

        let updated_log = sqlx::query_as::<_, ExecutionLog>(
            r#"UPDATE execution_logs SET
                status = $1,
                completed_at = NOW(),
                duration_ms = $2,
                output = $3,
                error_message = $4
               WHERE id = $5
               RETURNING *"#
        )
        .bind(status)
        .bind(test_result.duration_ms)
        .bind(&output)
        .bind(&error_message)
        .bind(&log.id)
        .fetch_one(&self.pool)
        .await?;

        // Unregister cancel flag
        if let Some(ref r) = self.registry {
            r.unregister(task_id);
        }

        // Update task status
        let task_status = if status == "completed" { "idle" } else if status == "cancelled" { "idle" } else { "failed" };
        sqlx::query("UPDATE tasks SET status = $1, updated_at = NOW() WHERE id = $2")
            .bind(task_status)
            .bind(task_id)
            .execute(&self.pool)
            .await?;

        tracing::info!("Task {} execution {}: {}", task_id, status,
            if status == "completed" { "success" } else { &error_message });

        // After successful completion, check and trigger dependent tasks
        if status == "completed" {
            let pool = self.pool.clone();
            let config = self.config.clone();
            let registry = self.registry.clone();
            let task_id_owned = *task_id;
            let triggered_by_for_deps = effective_triggered_by;
            tokio::spawn(async move {
                if let Err(e) = trigger_dependent_tasks(&pool, &config, registry, task_id_owned, triggered_by_for_deps).await {
                    tracing::error!("Failed to trigger dependent tasks for {}: {}", task_id_owned, e);
                }
            });
        }

        Ok(updated_log)
    }

    /// Run a script using an already-configured engine (with or without cancel flag).
    async fn run_script_with_engine(&self, engine: Engine, script_content: &str, parameters: &serde_json::Value) -> TestScriptResponse {
        let mut scope = Scope::new();
        self.inject_parameters(&mut scope, parameters);

        let output = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let output_clone = output.clone();

        let mut engine_with_print = engine;
        engine_with_print.on_print(move |msg| {
            if let Ok(mut guard) = output_clone.lock() {
                guard.push(msg.to_string());
            }
        });

        let start = std::time::Instant::now();
        let script_owned = script_content.to_string();

        let blocking_result = tokio::task::spawn_blocking(move || {
            engine_with_print.eval_with_scope::<Dynamic>(&mut scope, &script_owned)
        }).await;

        let duration = start.elapsed();
        let duration_ms = duration.as_millis() as i64;

        let output_str = output
            .lock()
            .map(|g| g.join("\n"))
            .unwrap_or_default();

        let result = match blocking_result {
            Ok(r) => r,
            Err(e) => {
                return TestScriptResponse {
                    success: false,
                    output: output_str,
                    error: Some(format!("脚本执行线程崩溃: {}", e)),
                    duration_ms,
                };
            }
        };

        match result {
            Ok(val) => {
                let final_output = if output_str.is_empty() {
                    format!("{}", val)
                } else if val.is_unit() {
                    output_str
                } else {
                    format!("{}\n=> {}", output_str, val)
                };
                TestScriptResponse { success: true, output: final_output, error: None, duration_ms }
            }
            Err(err) => {
                let error_msg = format_rhai_error(&err);
                // Distinguish a cancellation halt from a real error
                let is_cancel = error_msg.contains("任务已被取消");
                TestScriptResponse {
                    success: false,
                    output: output_str,
                    error: Some(if is_cancel { "任务已被取消".to_string() } else { error_msg }),
                    duration_ms,
                }
            }
        }
    }

    async fn resolve_valid_triggered_by(&self, triggered_by: Option<Uuid>) -> Result<Option<Uuid>, AppError> {
        let Some(user_id) = triggered_by else {
            return Ok(None);
        };

        let exists = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM users WHERE id = $1)"
        )
        .bind(user_id)
        .fetch_one(&self.pool)
        .await?;

        if exists {
            Ok(Some(user_id))
        } else {
            tracing::warn!(
                "Execution triggered_by user {} does not exist, falling back to NULL",
                user_id
            );
            Ok(None)
        }
    }

    pub fn inject_parameters(&self, scope: &mut Scope, parameters: &serde_json::Value) {
        if let Some(obj) = parameters.as_object() {
            for (key, value) in obj {
                match value {
                    serde_json::Value::String(s) => {
                        scope.push(key.clone(), s.clone());
                    }
                    serde_json::Value::Number(n) => {
                        if let Some(i) = n.as_i64() {
                            scope.push(key.clone(), i);
                        } else if let Some(f) = n.as_f64() {
                            scope.push(key.clone(), f);
                        }
                    }
                    serde_json::Value::Bool(b) => {
                        scope.push(key.clone(), *b);
                    }
                    _ => {
                        scope.push(key.clone(), value.to_string());
                    }
                }
            }
        }
    }

}

/// After a task completes successfully, find all tasks that depend on it and,
/// if all their dependencies are now satisfied, execute them automatically.
#[async_recursion::async_recursion]
async fn trigger_dependent_tasks(
    pool: &PgPool,
    config: &Config,
    registry: Option<CancellationRegistry>,
    completed_task_id: Uuid,
    triggered_by: Option<Uuid>,
) -> Result<(), AppError> {
    // Find all tasks that list the just-completed task as a dependency
    let downstream = sqlx::query_as::<_, crate::models::TaskDependency>(
        "SELECT * FROM task_dependencies WHERE depends_on_task_id = $1"
    )
    .bind(completed_task_id)
    .fetch_all(pool)
    .await?;

    for dep in downstream {
        let downstream_task_id = dep.task_id;

        // Check whether all dependencies of this downstream task are satisfied
        let unsatisfied: i64 = sqlx::query_scalar(
            r#"SELECT COUNT(*)
               FROM task_dependencies td
               WHERE td.task_id = $1
               AND NOT EXISTS (
                   SELECT 1 FROM execution_logs el
                   WHERE el.task_id = td.depends_on_task_id
                   AND el.status = 'completed'
               )"#
        )
        .bind(downstream_task_id)
        .fetch_one(pool)
        .await?;

        if unsatisfied > 0 {
            tracing::debug!(
                "Downstream task {} still has {} unsatisfied dependencies, skipping auto-trigger",
                downstream_task_id, unsatisfied
            );
            continue;
        }

        // Fetch the downstream task
        let task = match sqlx::query_as::<_, crate::models::Task>(
            "SELECT * FROM tasks WHERE id = $1 AND is_active = true AND status = 'idle'"
        )
        .bind(downstream_task_id)
        .fetch_optional(pool)
        .await? {
            Some(t) => t,
            None => {
                tracing::debug!("Downstream task {} not eligible for auto-trigger (not found or not idle)", downstream_task_id);
                continue;
            }
        };

        let script_id = match task.script_id {
            Some(sid) => sid,
            None => {
                tracing::warn!("Downstream task {} has no script, skipping auto-trigger", downstream_task_id);
                continue;
            }
        };

        let script = match sqlx::query_as::<_, crate::models::Script>(
            "SELECT * FROM scripts WHERE id = $1 AND is_active = true"
        )
        .bind(script_id)
        .fetch_optional(pool)
        .await? {
            Some(s) => s,
            None => {
                tracing::warn!("Downstream task {} script not found, skipping auto-trigger", downstream_task_id);
                continue;
            }
        };

        tracing::info!(
            "Auto-triggering downstream task {} ({}) because all dependencies are satisfied",
            downstream_task_id, task.name
        );

        let pool_clone = pool.clone();
        let config_clone = config.clone();
        let registry_clone = registry.clone();
        let content = script.content.clone();
        let params = task.parameters.clone();

        tokio::spawn(async move {
            let executor = match registry_clone {
                Some(r) => RhaiExecutor::with_registry(config_clone, pool_clone.clone(), r),
                None => RhaiExecutor::new(config_clone, pool_clone.clone()),
            };
            match executor.execute_task(
                &downstream_task_id,
                &script_id,
                &content,
                script.version,
                &params,
                triggered_by,
                "dependency",
            ).await {
                Ok(_) => tracing::info!("Auto-triggered task {} completed", downstream_task_id),
                Err(e) => tracing::error!("Auto-triggered task {} failed: {}", downstream_task_id, e),
            }
        });
    }

    Ok(())
}

fn format_rhai_error(err: &Box<EvalAltResult>) -> String {
    match err.position() {
        Position::NONE => format!("{}", err),
        pos => format!("行 {}: {}", pos.line().unwrap_or(0), err),
    }
}

/// Shared implementation for `json_stringify` and `to_json_string` Rhai functions.
/// Converts a Rhai Map to a JSON string using serde_json for correctness.
fn rhai_map_to_json_string(map: rhai::Map) -> String {
    fn dynamic_to_value(d: &Dynamic) -> serde_json::Value {
        if d.is_unit() {
            serde_json::Value::Null
        } else if let Some(b) = d.clone().try_cast::<bool>() {
            serde_json::Value::Bool(b)
        } else if let Some(i) = d.clone().try_cast::<i64>() {
            serde_json::Value::Number(i.into())
        } else if let Some(f) = d.clone().try_cast::<f64>() {
            serde_json::json!(f)
        } else if let Some(s) = d.clone().try_cast::<String>() {
            serde_json::Value::String(s)
        } else if let Some(arr) = d.clone().try_cast::<rhai::Array>() {
            serde_json::Value::Array(arr.iter().map(dynamic_to_value).collect())
        } else if let Some(m) = d.clone().try_cast::<rhai::Map>() {
            let obj: serde_json::Map<String, serde_json::Value> = m
                .iter()
                .map(|(k, v)| (k.to_string(), dynamic_to_value(v)))
                .collect();
            serde_json::Value::Object(obj)
        } else {
            serde_json::Value::String(d.to_string())
        }
    }

    let obj: serde_json::Map<String, serde_json::Value> = map
        .iter()
        .map(|(k, v)| (k.to_string(), dynamic_to_value(v)))
        .collect();
    serde_json::to_string(&serde_json::Value::Object(obj)).unwrap_or_else(|_| "{}".to_string())
}
