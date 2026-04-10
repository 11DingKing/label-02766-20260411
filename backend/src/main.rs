// -*- coding: utf-8 -*-
//! RhaiForge - Rust-based Task Orchestration and Management System
//!
//! A comprehensive task orchestration platform with Rhai scripting integration,
//! web-based management interface, and cron scheduling capabilities.

mod config;
mod db;
mod dto;
mod error;
mod handlers;
mod middleware;
mod models;
mod services;

use axum::{
    middleware as axum_middleware,
    routing::{delete, get, post, put},
    Extension, Router,
};
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::config::Config;
use crate::middleware::auth::{admin_middleware, auth_middleware};
use crate::services::cancel::CancellationRegistry;

#[tokio::main]
async fn main() {
    // Load environment variables
    dotenvy::dotenv().ok();

    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,rhaiforge_backend=debug".into()),
        )
        .init();

    tracing::info!("Starting RhaiForge Backend...");

    // Load configuration
    let config = Config::from_env();
    tracing::info!("Server will listen on {}:{}", config.server_host, config.server_port);

    // Initialize database connection pool
    let pool = db::init_pool(&config).await;

    // Initialize cancellation registry (shared across all routes)
    let cancel_registry = CancellationRegistry::new();

    // Initialize task scheduler
    match services::scheduler::TaskScheduler::new(pool.clone(), config.clone(), cancel_registry.clone()).await {
        Ok(scheduler) => {
            if let Err(e) = scheduler.start().await {
                tracing::error!("Failed to start task scheduler: {}", e);
            }
        }
        Err(e) => {
            tracing::error!("Failed to create task scheduler: {}", e);
        }
    }

    // Configure CORS
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Build public routes (no auth required)
    let public_routes = Router::new()
        .route("/api/auth/login", post(handlers::auth::login));

    // Build authenticated routes
    let auth_routes = Router::new()
        .route("/api/auth/me", get(handlers::auth::get_me))
        .route("/api/auth/register", post(handlers::auth::register))
        // Tasks
        .route("/api/tasks", get(handlers::task::list_tasks))
        .route("/api/tasks", post(handlers::task::create_task))
        .route("/api/tasks/:id", get(handlers::task::get_task))
        .route("/api/tasks/:id", put(handlers::task::update_task))
        .route("/api/tasks/:id", delete(handlers::task::delete_task))
        .route("/api/tasks/:id/execute", post(handlers::task::execute_task))
        .route("/api/tasks/:id/cancel", post(handlers::task::cancel_task))
        // Scripts
        .route("/api/scripts", get(handlers::script::list_scripts))
        .route("/api/scripts", post(handlers::script::create_script))
        .route("/api/scripts/:id", get(handlers::script::get_script))
        .route("/api/scripts/:id", put(handlers::script::update_script))
        .route("/api/scripts/:id", delete(handlers::script::delete_script))
        .route("/api/scripts/:id/test", post(handlers::script::test_script))
        .route("/api/scripts/:id/versions", get(handlers::script::get_script_versions))
        .route("/api/scripts/:id/rollback/:version", post(handlers::script::rollback_script))
        // Executions
        .route("/api/executions", get(handlers::execution::list_executions))
        .route("/api/executions/:id", get(handlers::execution::get_execution))
        // Dashboard
        .route("/api/dashboard/stats", get(handlers::dashboard::get_stats))
        // Workflow orchestration
        .route("/api/workflows/execute", post(handlers::workflow::execute_workflow))
        .layer(axum_middleware::from_fn(auth_middleware));

    // Build admin routes
    let admin_routes = Router::new()
        .route("/api/users", get(handlers::auth::list_users))
        .route("/api/users/:id", put(handlers::auth::update_user))
        .route("/api/users/:id", delete(handlers::auth::delete_user))
        .layer(axum_middleware::from_fn(admin_middleware))
        .layer(axum_middleware::from_fn(auth_middleware));

    // Combine all routes
    let app = Router::new()
        .merge(public_routes)
        .merge(auth_routes)
        .merge(admin_routes)
        .layer(Extension(pool))
        .layer(Extension(config.clone()))
        .layer(Extension(cancel_registry))
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    // Start server
    let addr = format!("{}:{}", config.server_host, config.server_port);
    tracing::info!("RhaiForge Backend listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind address");

    axum::serve(listener, app)
        .await
        .expect("Failed to start server");
}
