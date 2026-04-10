// -*- coding: utf-8 -*-
use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub jwt_expiration_hours: i64,
    pub server_host: String,
    pub server_port: u16,
    /// Wall-clock execution time limit (seconds) — enforced at the task level
    #[allow(dead_code)]
    pub rhai_max_execution_time: u64,
    pub rhai_max_operations: u64,
}

const WEAK_JWT_SECRET: &str = "rhaiforge_jwt_secret_key_change_in_production_2024";

impl Config {
    pub fn from_env() -> Self {
        let app_env = env::var("APP_ENV").unwrap_or_else(|_| "development".to_string());
        let is_production = matches!(app_env.as_str(), "production" | "prod");

        let jwt_secret = env::var("JWT_SECRET").unwrap_or_else(|_| WEAK_JWT_SECRET.to_string());

        if jwt_secret == WEAK_JWT_SECRET {
            if is_production {
                tracing::error!("============================================================");
                tracing::error!("  严重：JWT_SECRET 使用了默认弱密钥！");
                tracing::error!("  生产环境 (APP_ENV={}) 禁止使用默认密钥启动。", app_env);
                tracing::error!("  请设置环境变量: export JWT_SECRET=\"你的高强度随机字符串\"");
                tracing::error!("============================================================");
                panic!("生产环境检测到 JWT_SECRET 使用默认弱密钥，拒绝启动。请通过 JWT_SECRET 环境变量设置高强度密钥。");
            }
            tracing::warn!("============================================================");
            tracing::warn!("  JWT_SECRET 使用了默认弱密钥 (仅限开发环境)！");
            tracing::warn!("  生产部署前请务必通过环境变量覆盖:");
            tracing::warn!("  export JWT_SECRET=\"你的高强度随机字符串\"");
            tracing::warn!("  export APP_ENV=\"production\"");
            tracing::warn!("============================================================");
        }

        Self {
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "postgres://rhaiforge:rhaiforge_secret@localhost:5432/rhaiforge".to_string()),
            jwt_secret,
            jwt_expiration_hours: env::var("JWT_EXPIRATION_HOURS")
                .unwrap_or_else(|_| "24".to_string())
                .parse()
                .unwrap_or(24),
            server_host: env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            server_port: env::var("SERVER_PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()
                .unwrap_or(8080),
            rhai_max_execution_time: env::var("RHAI_MAX_EXECUTION_TIME")
                .unwrap_or_else(|_| "300".to_string())
                .parse()
                .unwrap_or(300),
            rhai_max_operations: env::var("RHAI_MAX_OPERATIONS")
                .unwrap_or_else(|_| "1000000".to_string())
                .parse()
                .unwrap_or(1_000_000),
        }
    }
}
