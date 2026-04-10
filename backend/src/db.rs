// -*- coding: utf-8 -*-
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

use crate::config::Config;

pub async fn init_pool(config: &Config) -> PgPool {
    tracing::info!("Connecting to database...");

    let pool = PgPoolOptions::new()
        .max_connections(20)
        .min_connections(5)
        .acquire_timeout(std::time::Duration::from_secs(10))
        .connect(&config.database_url)
        .await
        .expect("Failed to connect to database");

    tracing::info!("Database connection pool established");

    // Run schema initialization
    init_schema(&pool).await;

    // Initialize default data (users, sample scripts)
    init_default_data(&pool).await;

    pool
}

async fn init_schema(pool: &PgPool) {
    tracing::info!("Initializing database schema...");

    let schema = include_str!("../sql/schema.sql");

    sqlx::raw_sql(schema)
        .execute(pool)
        .await
        .expect("Failed to initialize database schema");

    tracing::info!("Database schema initialized successfully");
}

async fn init_default_data(pool: &PgPool) {
    // Check if admin user already exists
    let admin_exists: Option<(i64,)> = sqlx::query_as(
        "SELECT COUNT(*) FROM users WHERE username = 'admin'"
    )
    .fetch_optional(pool)
    .await
    .ok()
    .flatten();

    if admin_exists.map(|r| r.0).unwrap_or(0) > 0 {
        tracing::info!("Default users already exist, skipping initialization");
        return;
    }

    tracing::info!("Creating default users...");

    // Create admin user (password: admin123)
    let admin_hash = bcrypt::hash("admin123", 12).expect("Failed to hash admin password");
    sqlx::query(
        "INSERT INTO users (username, password_hash, email, role, is_active) VALUES ($1, $2, $3, $4, true)"
    )
    .bind("admin")
    .bind(&admin_hash)
    .bind("admin@rhaiforge.local")
    .bind("admin")
    .execute(pool)
    .await
    .expect("Failed to create admin user");

    // Create regular user (password: user123)
    let user_hash = bcrypt::hash("user123", 12).expect("Failed to hash user password");
    sqlx::query(
        "INSERT INTO users (username, password_hash, email, role, is_active) VALUES ($1, $2, $3, $4, true)"
    )
    .bind("user")
    .bind(&user_hash)
    .bind("user@rhaiforge.local")
    .bind("user")
    .execute(pool)
    .await
    .expect("Failed to create regular user");

    tracing::info!("Default users created: admin/admin123, user/user123");

    // Create sample script
    let admin_id: Option<(uuid::Uuid,)> = sqlx::query_as(
        "SELECT id FROM users WHERE username = 'admin'"
    )
    .fetch_optional(pool)
    .await
    .ok()
    .flatten();

    if let Some((admin_id,)) = admin_id {
        let sample_content = r#"// RhaiForge 示例脚本
// 这是一个简单的 Rhai 脚本示例

let greeting = "Hello from RhaiForge!";
print(greeting);

// 数学运算
let x = 10;
let y = 20;
let sum = x + y;
print("计算结果: " + sum.to_string());

// 返回值
sum"#;

        sqlx::query(
            "INSERT INTO scripts (name, description, content, version, created_by) VALUES ($1, $2, $3, 1, $4)"
        )
        .bind("Hello World")
        .bind("示例脚本 - 演示基本的 Rhai 脚本功能")
        .bind(sample_content)
        .bind(admin_id)
        .execute(pool)
        .await
        .ok();

        // Create version record
        let script_id: Option<(uuid::Uuid,)> = sqlx::query_as(
            "SELECT id FROM scripts WHERE name = 'Hello World' LIMIT 1"
        )
        .fetch_optional(pool)
        .await
        .ok()
        .flatten();

        if let Some((script_id,)) = script_id {
            sqlx::query(
                "INSERT INTO script_versions (script_id, version, content, change_note, created_by) VALUES ($1, 1, $2, '初始版本', $3)"
            )
            .bind(script_id)
            .bind(sample_content)
            .bind(admin_id)
            .execute(pool)
            .await
            .ok();
        }

        tracing::info!("Sample script created: Hello World");

        // Create a second sample script for data processing
        let data_script_content = r#"// 数据处理示例脚本
// 演示数组操作和统计计算

let data = [10, 25, 30, 15, 45, 20, 35, 8, 50, 12];
let total = 0;
let max_val = data[0];
let min_val = data[0];

for val in data {
    total += val;
    if val > max_val { max_val = val; }
    if val < min_val { min_val = val; }
}

let avg = total / data.len();
log_info("总计: " + total);
log_info("平均值: " + avg);
log_info("最大值: " + max_val);
log_info("最小值: " + min_val);

let result = json_stringify(#{
    total: total,
    avg: avg,
    max: max_val,
    min: min_val
});
log_info("统计结果: " + result);
result"#;

        sqlx::query(
            "INSERT INTO scripts (name, description, content, version, created_by) VALUES ($1, $2, $3, 1, $4)"
        )
        .bind("数据统计分析")
        .bind("演示数组遍历、统计计算和 JSON 输出")
        .bind(data_script_content)
        .bind(admin_id)
        .execute(pool)
        .await
        .ok();

        // Create a cron job sample script
        let cron_script_content = r#"// 定时心跳检测脚本
// 适合设置为定时循环任务

let ts = now_datetime();
log_info("心跳检测执行: " + ts);

let uuid = gen_uuid();
log_info("本次执行 ID: " + uuid);

// 模拟业务检查
let status = "healthy";
log_info("系统状态: " + status);
status"#;

        sqlx::query(
            "INSERT INTO scripts (name, description, content, version, created_by) VALUES ($1, $2, $3, 1, $4)"
        )
        .bind("系统心跳检测")
        .bind("定时心跳检测脚本，适合配置为循环任务")
        .bind(cron_script_content)
        .bind(admin_id)
        .execute(pool)
        .await
        .ok();

        // Get the script IDs for task creation
        let scripts: Vec<(uuid::Uuid, String)> = sqlx::query_as(
            "SELECT id, name FROM scripts WHERE created_by = $1 ORDER BY created_at"
        )
        .bind(admin_id)
        .fetch_all(pool)
        .await
        .unwrap_or_default();

        if scripts.len() >= 2 {
            let hello_script_id = scripts[0].0;
            let data_script_id = scripts[1].0;

            // Create sample tasks
            let task1_id: Option<(uuid::Uuid,)> = sqlx::query_as(
                r#"INSERT INTO tasks (name, description, script_id, schedule_type, parameters, priority, created_by)
                   VALUES ($1, $2, $3, 'manual', '{"greeting": "world"}', 5, $4) RETURNING id"#
            )
            .bind("Hello World 任务")
            .bind("运行 Hello World 示例脚本")
            .bind(hello_script_id)
            .bind(admin_id)
            .fetch_optional(pool)
            .await
            .ok()
            .flatten();

            let task2_id: Option<(uuid::Uuid,)> = sqlx::query_as(
                r#"INSERT INTO tasks (name, description, script_id, schedule_type, parameters, priority, created_by)
                   VALUES ($1, $2, $3, 'manual', '{}', 3, $4) RETURNING id"#
            )
            .bind("数据统计分析任务")
            .bind("执行数据统计分析脚本，汇总数值")
            .bind(data_script_id)
            .bind(admin_id)
            .fetch_optional(pool)
            .await
            .ok()
            .flatten();

            // Create sample execution logs so the dashboard shows actual activity
            if let Some((t1_id,)) = task1_id {
                sqlx::query(
                    r#"INSERT INTO execution_logs (task_id, script_id, script_version, status, output, duration_ms, parameters, triggered_by, trigger_type, completed_at)
                       VALUES ($1, $2, 1, 'completed', 'Hello from RhaiForge!\n计算结果: 30\n=> 30', 45, '{"greeting": "world"}', $3, 'manual', NOW())"#
                )
                .bind(t1_id)
                .bind(hello_script_id)
                .bind(admin_id)
                .execute(pool)
                .await
                .ok();

                // Update task status after execution
                sqlx::query("UPDATE tasks SET status = 'idle', updated_at = NOW() WHERE id = $1")
                    .bind(t1_id)
                    .execute(pool)
                    .await
                    .ok();
            }

            if let Some((t2_id,)) = task2_id {
                sqlx::query(
                    r#"INSERT INTO execution_logs (task_id, script_id, script_version, status, output, duration_ms, parameters, triggered_by, trigger_type, completed_at)
                       VALUES ($1, $2, 1, 'completed', '总计: 250\n平均值: 25\n最大值: 50\n最小值: 8\n统计结果: {"total":250,"avg":25,"max":50,"min":8}', 62, '{}', $3, 'manual', NOW())"#
                )
                .bind(t2_id)
                .bind(data_script_id)
                .bind(admin_id)
                .execute(pool)
                .await
                .ok();

                sqlx::query("UPDATE tasks SET status = 'idle', updated_at = NOW() WHERE id = $1")
                    .bind(t2_id)
                    .execute(pool)
                    .await
                    .ok();
            }

            tracing::info!("Sample tasks and execution records created");
        }
    }
}
