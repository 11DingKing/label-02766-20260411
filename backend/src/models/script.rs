// -*- coding: utf-8 -*-
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Script {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub content: String,
    pub version: i32,
    pub is_active: bool,
    pub created_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ScriptVersion {
    pub id: Uuid,
    pub script_id: Uuid,
    pub version: i32,
    pub content: String,
    pub change_note: String,
    pub created_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}
