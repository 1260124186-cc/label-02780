//! 统一 API 响应格式模块
//!
//! 提供标准化的 API 响应结构，确保所有端点返回一致的格式。
//! 支持成功响应、分页响应和错误响应。

use actix_web::HttpResponse;
use serde::Serialize;

/// 统一成功响应包装器
///
/// 所有 API 成功响应都使用此结构，确保格式一致：
/// ```json
/// {
///     "success": true,
///     "data": { ... },
///     "message": "操作成功"
/// }
/// ```
#[derive(Debug, Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub success: bool,
    pub data: T,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    /// 创建成功响应
    pub fn ok(data: T) -> HttpResponse {
        HttpResponse::Ok().json(Self {
            success: true,
            data,
            message: None,
        })
    }

    /// 创建带消息的成功响应
    pub fn ok_with_message(data: T, message: impl Into<String>) -> HttpResponse {
        HttpResponse::Ok().json(Self {
            success: true,
            data,
            message: Some(message.into()),
        })
    }

    /// 创建 201 Created 响应
    pub fn created(data: T) -> HttpResponse {
        HttpResponse::Created().json(Self {
            success: true,
            data,
            message: Some("创建成功".to_string()),
        })
    }
}

/// 通用分页响应结构
///
/// 将分页逻辑从各个 service 中抽取出来，提供统一的分页计算和响应格式。
///
/// ```json
/// {
///     "items": [...],
///     "pagination": {
///         "page": 1,
///         "per_page": 10,
///         "total": 100,
///         "total_pages": 10,
///         "has_next": true,
///         "has_prev": false
///     }
/// }
/// ```
#[derive(Debug, Serialize, Clone)]
pub struct PaginatedResponse<T: Serialize> {
    pub items: Vec<T>,
    pub pagination: PaginationMeta,
}

/// 分页元数据
#[derive(Debug, Serialize, Clone)]
pub struct PaginationMeta {
    /// 当前页码（从 1 开始）
    pub page: i64,
    /// 每页条数
    pub per_page: i64,
    /// 总记录数
    pub total: i64,
    /// 总页数
    pub total_pages: i64,
    /// 是否有下一页
    pub has_next: bool,
    /// 是否有上一页
    pub has_prev: bool,
}

impl PaginationMeta {
    /// 从总数和分页参数计算分页元数据
    ///
    /// # 参数
    /// - `page` — 当前页码（从 1 开始）
    /// - `per_page` — 每页条数
    /// - `total` — 总记录数
    pub fn new(page: i64, per_page: i64, total: i64) -> Self {
        let total_pages = if total == 0 {
            0
        } else {
            (total as f64 / per_page as f64).ceil() as i64
        };

        Self {
            page,
            per_page,
            total,
            total_pages,
            has_next: page < total_pages,
            has_prev: page > 1,
        }
    }

    /// 计算 SQL OFFSET 值
    pub fn offset(&self) -> i64 {
        (self.page - 1) * self.per_page
    }
}

impl<T: Serialize> PaginatedResponse<T> {
    /// 创建分页响应
    pub fn new(items: Vec<T>, page: i64, per_page: i64, total: i64) -> Self {
        Self {
            items,
            pagination: PaginationMeta::new(page, per_page, total),
        }
    }
}

/// 空数据响应（用于删除等无返回值的操作）
#[derive(Debug, Serialize)]
pub struct EmptyData;

/// 快捷方法：返回删除成功响应
pub fn deleted_response(message: impl Into<String>) -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "message": message.into()
    }))
}
