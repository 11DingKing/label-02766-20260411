// -*- coding: utf-8 -*-
use serde::{Deserialize, Deserializer, Serialize};
use uuid::Uuid;
use validator::Validate;

fn empty_string_as_none<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    let opt = Option::<String>::deserialize(deserializer)?;
    Ok(opt.filter(|s| !s.trim().is_empty()))
}

#[derive(Debug, Deserialize, Validate)]
pub struct LoginRequest {
    #[validate(length(min = 1, message = "用户名不能为空"))]
    pub username: String,
    #[validate(length(min = 1, message = "密码不能为空"))]
    pub password: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct RegisterRequest {
    #[validate(length(min = 2, max = 50, message = "用户名长度为2-50个字符"))]
    pub username: String,
    #[validate(length(min = 6, max = 100, message = "密码长度为6-100个字符"))]
    pub password: String,
    #[validate(email(message = "邮箱格式不正确"))]
    #[serde(default, deserialize_with = "empty_string_as_none")]
    pub email: Option<String>,
    pub role: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TokenResponse {
    pub token: String,
    pub token_type: String,
    pub expires_in: i64,
}

#[derive(Debug, Serialize)]
pub struct UserInfo {
    pub id: Uuid,
    pub username: String,
    pub email: Option<String>,
    pub role: String,
    pub is_active: bool,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateUserRequest {
    #[validate(email(message = "邮箱格式不正确"))]
    #[serde(default, deserialize_with = "empty_string_as_none")]
    pub email: Option<String>,
    pub role: Option<String>,
    pub is_active: Option<bool>,
    #[validate(length(min = 6, max = 100, message = "密码长度为6-100个字符"))]
    pub password: Option<String>,
}
