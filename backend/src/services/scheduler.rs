// -*- coding: utf-8 -*-
use sqlx::PgPool;

use tokio_cron_scheduler::{Job, JobScheduler};

use crate::config::Config;
use crate::models::{Task, TaskDependency, Script};
use crate::services::cancel::CancellationRegistry;
use crate::services::executor::RhaiExecutor;

/// Task Scheduler Service
/// Manages cron-based recurring tasks and one-time scheduled tasks
pub struct TaskScheduler {
    scheduler: JobScheduler,
    pool: PgPool,
    config: Config,
    registry: CancellationRegistry,
}

impl TaskScheduler {
    pub async fn new(pool: PgPool, config: Config, registry: CancellationRegistry) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let scheduler = JobScheduler::new().await?;
        Ok(Self { scheduler, pool, config, registry })
    }

    /// Start the scheduler and load all active recurring tasks
    pub async fn start(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        tracing::info!("Starting task scheduler...");

        // Load all active recurring tasks
        let tasks = sqlx::query_as::<_, Task>(
            "SELECT * FROM tasks WHERE is_active = true AND schedule_type = 'recurring' AND cron_expression != ''"
        )
        .fetch_all(&self.pool)
        .await
        .unwrap_or_default();

        tracing::info!("Found {} recurring tasks to schedule", tasks.len());

        for task in &tasks {
            if let Err(e) = self.schedule_task(task).await {
                tracing::error!("Failed to schedule task {}: {}", task.name, e);
            }
        }

        // Start the scheduler
        self.scheduler.start().await?;

        // Add a cleanup job that runs every minute to handle one-time tasks
        let pool_clone = self.pool.clone();
        let config_clone = self.config.clone();
        let registry_clone2 = self.registry.clone();

        let cleanup_job = Job::new_async("0 * * * * *", move |_uuid, _lock| {
            let pool = pool_clone.clone();
            let config = config_clone.clone();
            let registry = registry_clone2.clone();
            Box::pin(async move {
                if let Err(e) = check_one_time_tasks(&pool, &config, &registry).await {
                    tracing::error!("Error checking one-time tasks: {}", e);
                }
            })
        })?;

        self.scheduler.add(cleanup_job).await?;

        tracing::info!("Task scheduler started successfully");
        Ok(())
    }

    async fn schedule_task(&self, task: &Task) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let cron_expr = &task.cron_expression;
        if cron_expr.is_empty() {
            return Ok(());
        }

        let task_id = task.id;
        let pool_clone = self.pool.clone();
        let config_clone = self.config.clone();
        let registry_clone = self.registry.clone();

        let job = Job::new_async(cron_expr.as_str(), move |_uuid, _lock| {
            let pool = pool_clone.clone();
            let config = config_clone.clone();
            let registry = registry_clone.clone();
            let tid = task_id;
            Box::pin(async move {
                tracing::info!("Scheduled execution triggered for task: {}", tid);
                if let Err(e) = execute_scheduled_task(&pool, &config, &registry, &tid).await {
                    tracing::error!("Scheduled task {} execution failed: {}", tid, e);
                }
            })
        })?;

        self.scheduler.add(job).await?;
        tracing::info!("Scheduled task: {} with cron: {}", task.name, cron_expr);
        Ok(())
    }
}

async fn execute_scheduled_task(pool: &PgPool, config: &Config, registry: &CancellationRegistry, task_id: &uuid::Uuid) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let task = sqlx::query_as::<_, Task>(
        "SELECT * FROM tasks WHERE id = $1 AND is_active = true"
    )
    .bind(task_id)
    .fetch_optional(pool)
    .await?
    .ok_or("Task not found")?;

    // Check dependencies before scheduled execution
    let deps = sqlx::query_as::<_, TaskDependency>(
        "SELECT * FROM task_dependencies WHERE task_id = $1"
    )
    .bind(task_id)
    .fetch_all(pool)
    .await?;

    for dep in &deps {
        let dep_task = sqlx::query_as::<_, Task>(
            "SELECT * FROM tasks WHERE id = $1"
        )
        .bind(&dep.depends_on_task_id)
        .fetch_optional(pool)
        .await?;

        if let Some(dep_task) = dep_task {
            if dep_task.status == "running" || dep_task.status == "failed" {
                tracing::warn!(
                    "Skipping scheduled task {} - dependency '{}' has status '{}'",
                    task.name, dep_task.name, dep_task.status
                );
                return Ok(());
            }
        }
    }

    let script_id = task.script_id.ok_or("Task has no associated script")?;

    let script = sqlx::query_as::<_, Script>(
        "SELECT * FROM scripts WHERE id = $1 AND is_active = true"
    )
    .bind(&script_id)
    .fetch_optional(pool)
    .await?
    .ok_or("Script not found")?;

    let executor = RhaiExecutor::with_registry(config.clone(), pool.clone(), registry.clone());

    executor.execute_task(
        task_id,
        &script_id,
        &script.content,
        script.version,
        &task.parameters,
        None,
        "scheduled",
    ).await?;

    Ok(())
}

async fn check_one_time_tasks(pool: &PgPool, config: &Config, registry: &CancellationRegistry) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let tasks = sqlx::query_as::<_, Task>(
        "SELECT * FROM tasks WHERE is_active = true AND schedule_type = 'one_time' AND status = 'idle' AND scheduled_at IS NOT NULL AND scheduled_at <= NOW()"
    )
    .fetch_all(pool)
    .await?;

    for task in &tasks {
        tracing::info!("One-time task triggered: {}", task.name);
        if let Err(e) = execute_scheduled_task(pool, config, registry, &task.id).await {
            tracing::error!("One-time task {} execution failed: {}", task.name, e);
        }
    }

    Ok(())
}
