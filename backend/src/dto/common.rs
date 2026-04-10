// -*- coding: utf-8 -*-
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub code: i32,
    pub message: String,
    pub data: Option<T>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            code: 200,
            message: "success".to_string(),
            data: Some(data),
        }
    }

    pub fn success_with_message(data: T, message: &str) -> Self {
        Self {
            code: 200,
            message: message.to_string(),
            data: Some(data),
        }
    }
}

impl ApiResponse<()> {
    #[allow(dead_code)]
    pub fn ok() -> Self {
        Self {
            code: 200,
            message: "success".to_string(),
            data: None,
        }
    }

    pub fn ok_with_message(message: &str) -> Self {
        Self {
            code: 200,
            message: message.to_string(),
            data: None,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct PageRequest {
    pub page: Option<i64>,
    pub page_size: Option<i64>,
    pub keyword: Option<String>,
    pub status: Option<String>,
}

impl PageRequest {
    pub fn offset(&self) -> i64 {
        let page = self.page.unwrap_or(1).max(1);
        let size = self.page_size.unwrap_or(20);
        (page - 1) * size
    }

    pub fn limit(&self) -> i64 {
        self.page_size.unwrap_or(20).min(100).max(1)
    }
}

#[derive(Debug, Serialize)]
pub struct PageResponse<T: Serialize> {
    pub items: Vec<T>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    pub total_pages: i64,
}

impl<T: Serialize> PageResponse<T> {
    pub fn new(items: Vec<T>, total: i64, page: i64, page_size: i64) -> Self {
        let total_pages = (total as f64 / page_size as f64).ceil() as i64;
        Self {
            items,
            total,
            page,
            page_size,
            total_pages,
        }
    }
}
