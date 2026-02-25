//! 统一错误处理模块
//!
//! 提供结构化的错误处理机制，包含：
//! - 业务错误码（`error_code`）：用于前端精确匹配和国际化
//! - 人类可读的错误消息（`message`）：面向用户展示
//! - 详细错误信息（`details`）：面向开发者的调试信息
//! - 请求追踪 ID（`request_id`）：关联日志，快速定位问题
//!
//! 错误码规范：
//! - `AUTH_xxx` — 认证与授权相关错误
//! - `USER_xxx` — 用户管理相关错误
//! - `POST_xxx` — 文章相关错误
//! - `COMMENT_xxx` — 评论相关错误
//! - `CATEGORY_xxx` / `TAG_xxx` — 分类/标签相关错误
//! - `VALIDATION_xxx` — 输入验证错误
//! - `DB_xxx` — 数据库相关错误
//! - `INTERNAL_xxx` — 服务器内部错误

use actix_web::{HttpResponse, ResponseError};
use serde::Serialize;
use std::fmt;
use uuid::Uuid;

// ==================== 错误码常量 ====================

/// 认证与授权错误码
pub mod error_codes {
    // --- 认证 (1xxx) ---
    pub const AUTH_TOKEN_MISSING: &str = "AUTH_1001";
    pub const AUTH_TOKEN_INVALID: &str = "AUTH_1002";
    pub const AUTH_TOKEN_EXPIRED: &str = "AUTH_1003";
    pub const AUTH_LOGIN_FAILED: &str = "AUTH_1004";
    pub const AUTH_ACCOUNT_DISABLED: &str = "AUTH_1005";
    pub const AUTH_PERMISSION_DENIED: &str = "AUTH_1006";
    pub const AUTH_ADMIN_REQUIRED: &str = "AUTH_1007";
    pub const AUTH_RATE_LIMITED: &str = "AUTH_1008";

    // --- 用户 (2xxx) ---
    pub const USER_NOT_FOUND: &str = "USER_2001";
    pub const USER_ALREADY_EXISTS: &str = "USER_2002";
    pub const USER_EMAIL_EXISTS: &str = "USER_2003";

    // --- 文章 (3xxx) ---
    pub const POST_NOT_FOUND: &str = "POST_3001";
    pub const POST_SLUG_EXISTS: &str = "POST_3002";
    pub const POST_PERMISSION_DENIED: &str = "POST_3003";

    // --- 评论 (4xxx) ---
    pub const COMMENT_NOT_FOUND: &str = "COMMENT_4001";
    pub const COMMENT_POST_NOT_FOUND: &str = "COMMENT_4002";

    // --- 分类/标签 (5xxx) ---
    pub const CATEGORY_NOT_FOUND: &str = "CATEGORY_5001";
    pub const CATEGORY_ALREADY_EXISTS: &str = "CATEGORY_5002";
    pub const TAG_NOT_FOUND: &str = "TAG_5001";
    pub const TAG_ALREADY_EXISTS: &str = "TAG_5002";

    // --- 验证 (6xxx) ---
    pub const VALIDATION_FAILED: &str = "VALIDATION_6001";
    pub const VALIDATION_INVALID_FORMAT: &str = "VALIDATION_6002";
    pub const VALIDATION_PAYLOAD_TOO_LARGE: &str = "VALIDATION_6003";
    pub const VALIDATION_PASSWORD_WEAK: &str = "VALIDATION_6004";

    // --- 数据库 (7xxx) ---
    pub const DB_CONNECTION_ERROR: &str = "DB_7001";
    pub const DB_QUERY_ERROR: &str = "DB_7002";
    pub const DB_UNIQUE_VIOLATION: &str = "DB_7003";
    pub const DB_FOREIGN_KEY_VIOLATION: &str = "DB_7004";

    // --- 内部错误 (9xxx) ---
    pub const INTERNAL_ERROR: &str = "INTERNAL_9001";
    pub const INTERNAL_TEMPLATE_ERROR: &str = "INTERNAL_9002";
    pub const INTERNAL_CRYPTO_ERROR: &str = "INTERNAL_9003";
}

// ==================== 错误响应结构 ====================

/// 统一错误响应 JSON 结构
///
/// 示例响应：
/// ```json
/// {
///   "code": 401,
///   "error_code": "AUTH_1004",
///   "message": "用户名或密码错误",
///   "details": "用户名 'admin' 的密码验证失败",
///   "request_id": "550e8400-e29b-41d4-a716-446655440000"
/// }
/// ```
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    /// HTTP 状态码（如 400, 401, 404, 500）
    pub code: u16,
    /// 业务错误码（如 "AUTH_1004"），前端可据此做精确匹配和国际化
    pub error_code: String,
    /// 面向用户的错误描述
    pub message: String,
    /// 面向开发者的详细错误信息（生产环境可选择隐藏）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
    /// 请求追踪 ID，用于关联服务端日志
    pub request_id: String,
}

// ==================== 核心错误枚举 ====================

/// 应用全局错误枚举
///
/// 每个变体携带：
/// - `error_code` — 业务错误码
/// - `message` — 用户可见的错误描述
/// - `details` — 可选的开发者调试信息
#[derive(Debug)]
pub struct AppError {
    /// HTTP 状态码
    pub status: actix_web::http::StatusCode,
    /// 业务错误码
    pub error_code: String,
    /// 面向用户的错误消息
    pub message: String,
    /// 面向开发者的详细信息
    pub details: Option<String>,
}

impl AppError {
    /// 创建一个新的 AppError
    fn new(
        status: actix_web::http::StatusCode,
        error_code: &str,
        message: impl Into<String>,
    ) -> Self {
        Self {
            status,
            error_code: error_code.to_string(),
            message: message.into(),
            details: None,
        }
    }

    /// 附加详细错误信息（链式调用）
    pub fn with_details(mut self, details: impl Into<String>) -> Self {
        self.details = Some(details.into());
        self
    }

    // ===== 400 Bad Request =====

    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::new(
            actix_web::http::StatusCode::BAD_REQUEST,
            error_codes::VALIDATION_INVALID_FORMAT,
            message,
        )
    }

    // ===== 401 Unauthorized =====

    pub fn token_missing() -> Self {
        Self::new(
            actix_web::http::StatusCode::UNAUTHORIZED,
            error_codes::AUTH_TOKEN_MISSING,
            "未提供认证令牌",
        )
    }

    pub fn token_invalid() -> Self {
        Self::new(
            actix_web::http::StatusCode::UNAUTHORIZED,
            error_codes::AUTH_TOKEN_INVALID,
            "认证令牌无效",
        )
    }

    pub fn token_expired() -> Self {
        Self::new(
            actix_web::http::StatusCode::UNAUTHORIZED,
            error_codes::AUTH_TOKEN_EXPIRED,
            "认证令牌已过期",
        )
    }

    pub fn login_failed() -> Self {
        Self::new(
            actix_web::http::StatusCode::UNAUTHORIZED,
            error_codes::AUTH_LOGIN_FAILED,
            "用户名或密码错误",
        )
    }

    // ===== 403 Forbidden =====

    pub fn account_disabled() -> Self {
        Self::new(
            actix_web::http::StatusCode::FORBIDDEN,
            error_codes::AUTH_ACCOUNT_DISABLED,
            "账号已被禁用",
        )
    }

    pub fn permission_denied(message: impl Into<String>) -> Self {
        Self::new(
            actix_web::http::StatusCode::FORBIDDEN,
            error_codes::AUTH_PERMISSION_DENIED,
            message,
        )
    }

    pub fn admin_required() -> Self {
        Self::new(
            actix_web::http::StatusCode::FORBIDDEN,
            error_codes::AUTH_ADMIN_REQUIRED,
            "需要管理员权限",
        )
    }

    // ===== 404 Not Found =====

    pub fn user_not_found(user_id: i32) -> Self {
        Self::new(
            actix_web::http::StatusCode::NOT_FOUND,
            error_codes::USER_NOT_FOUND,
            "用户不存在",
        )
        .with_details(format!("用户 ID: {}", user_id))
    }

    pub fn post_not_found(identifier: &str) -> Self {
        Self::new(
            actix_web::http::StatusCode::NOT_FOUND,
            error_codes::POST_NOT_FOUND,
            "文章不存在",
        )
        .with_details(format!("文章标识: {}", identifier))
    }

    pub fn comment_not_found(comment_id: i32) -> Self {
        Self::new(
            actix_web::http::StatusCode::NOT_FOUND,
            error_codes::COMMENT_NOT_FOUND,
            "评论不存在",
        )
        .with_details(format!("评论 ID: {}", comment_id))
    }

    pub fn category_not_found(cat_id: i32) -> Self {
        Self::new(
            actix_web::http::StatusCode::NOT_FOUND,
            error_codes::CATEGORY_NOT_FOUND,
            "分类不存在",
        )
        .with_details(format!("分类 ID: {}", cat_id))
    }

    pub fn tag_not_found(tag_id: i32) -> Self {
        Self::new(
            actix_web::http::StatusCode::NOT_FOUND,
            error_codes::TAG_NOT_FOUND,
            "标签不存在",
        )
        .with_details(format!("标签 ID: {}", tag_id))
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(
            actix_web::http::StatusCode::NOT_FOUND,
            error_codes::POST_NOT_FOUND,
            message,
        )
    }

    // ===== 409 Conflict =====

    pub fn user_already_exists(field: &str) -> Self {
        Self::new(
            actix_web::http::StatusCode::CONFLICT,
            error_codes::USER_ALREADY_EXISTS,
            "用户名或邮箱已存在",
        )
        .with_details(format!("冲突字段: {}", field))
    }

    pub fn conflict(error_code: &str, message: impl Into<String>) -> Self {
        Self::new(actix_web::http::StatusCode::CONFLICT, error_code, message)
    }

    // ===== 422 Validation Error =====

    pub fn validation_error(message: impl Into<String>) -> Self {
        Self::new(
            actix_web::http::StatusCode::UNPROCESSABLE_ENTITY,
            error_codes::VALIDATION_FAILED,
            message,
        )
    }

    // ===== 500 Internal Error =====

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(
            actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
            error_codes::INTERNAL_ERROR,
            message,
        )
    }

    pub fn db_error(details: impl Into<String>) -> Self {
        Self::new(
            actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
            error_codes::DB_QUERY_ERROR,
            "数据库操作失败",
        )
        .with_details(details.into())
    }

    pub fn template_error(details: impl Into<String>) -> Self {
        Self::new(
            actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
            error_codes::INTERNAL_TEMPLATE_ERROR,
            "页面渲染失败",
        )
        .with_details(details.into())
    }

    // ===== 向后兼容的构造函数 =====
    // 以下方法保持与旧 API 兼容，逐步迁移后可移除

    #[deprecated(note = "请使用更具体的构造函数，如 AppError::bad_request()")]
    pub fn bad_request_compat(msg: String) -> Self {
        Self::bad_request(msg)
    }
}

// ==================== Display & ResponseError ====================

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}: {}", self.error_code, self.status, self.message)
    }
}

impl ResponseError for AppError {
    fn status_code(&self) -> actix_web::http::StatusCode {
        self.status
    }

    fn error_response(&self) -> HttpResponse {
        let request_id = Uuid::new_v4().to_string();

        // 记录结构化日志，包含错误码和追踪 ID
        match self.status.as_u16() {
            500..=599 => {
                tracing::error!(
                    error_code = %self.error_code,
                    request_id = %request_id,
                    details = ?self.details,
                    "服务器错误: {}",
                    self.message
                );
            }
            400..=499 => {
                tracing::warn!(
                    error_code = %self.error_code,
                    request_id = %request_id,
                    details = ?self.details,
                    "客户端错误: {}",
                    self.message
                );
            }
            _ => {
                tracing::info!(
                    error_code = %self.error_code,
                    request_id = %request_id,
                    "错误响应: {}",
                    self.message
                );
            }
        }

        HttpResponse::build(self.status).json(ErrorResponse {
            code: self.status.as_u16(),
            error_code: self.error_code.clone(),
            message: self.message.clone(),
            details: self.details.clone(),
            request_id,
        })
    }
}

// ==================== From 转换实现 ====================

/// 从 Diesel 数据库错误自动转换
///
/// 根据具体的数据库错误类型映射到不同的业务错误码：
/// - `NotFound` → 404 + 通用 "资源未找到"
/// - `UniqueViolation` → 409 + 包含冲突字段信息
/// - `ForeignKeyViolation` → 400 + 关联资源不存在
/// - `QueryBuilderError` → 500 + 查询构建错误详情
/// - 其他 → 500 + 记录完整错误日志
impl From<diesel::result::Error> for AppError {
    fn from(err: diesel::result::Error) -> Self {
        match err {
            diesel::result::Error::NotFound => AppError::new(
                actix_web::http::StatusCode::NOT_FOUND,
                error_codes::POST_NOT_FOUND,
                "资源未找到",
            ),
            diesel::result::Error::DatabaseError(
                diesel::result::DatabaseErrorKind::UniqueViolation,
                ref info,
            ) => {
                // 从数据库错误信息中提取冲突的字段/约束名
                let constraint = info.constraint_name().unwrap_or("unknown");
                let detail = info.details().unwrap_or_else(|| info.message());
                tracing::warn!(
                    constraint = %constraint,
                    "唯一约束冲突: {}",
                    info.message()
                );
                AppError::new(
                    actix_web::http::StatusCode::CONFLICT,
                    error_codes::DB_UNIQUE_VIOLATION,
                    format!("数据重复: {}", info.message()),
                )
                .with_details(format!("约束: {}, 详情: {}", constraint, detail))
            }
            diesel::result::Error::DatabaseError(
                diesel::result::DatabaseErrorKind::ForeignKeyViolation,
                ref info,
            ) => {
                let constraint = info.constraint_name().unwrap_or("unknown");
                tracing::warn!(
                    constraint = %constraint,
                    "外键约束冲突: {}",
                    info.message()
                );
                AppError::new(
                    actix_web::http::StatusCode::BAD_REQUEST,
                    error_codes::DB_FOREIGN_KEY_VIOLATION,
                    "关联的资源不存在或无法删除",
                )
                .with_details(format!("外键约束: {}, 详情: {}", constraint, info.message()))
            }
            diesel::result::Error::QueryBuilderError(ref cause) => {
                tracing::error!("查询构建错误: {:?}", cause);
                AppError::new(
                    actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
                    error_codes::DB_QUERY_ERROR,
                    "数据库查询构建失败",
                )
                .with_details(format!("QueryBuilderError: {}", cause))
            }
            _ => {
                tracing::error!("数据库错误: {:?}", err);
                AppError::new(
                    actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
                    error_codes::DB_QUERY_ERROR,
                    "数据库操作失败",
                )
                .with_details(format!("{:?}", err))
            }
        }
    }
}

/// 从连接池错误自动转换
///
/// 区分超时和其他连接错误，提供不同的错误信息。
impl From<r2d2::Error> for AppError {
    fn from(err: r2d2::Error) -> Self {
        let err_str = err.to_string();
        tracing::error!(error = %err_str, "数据库连接池错误");

        let details = if err_str.contains("Timeout") || err_str.contains("timeout") {
            "连接池超时，所有连接均被占用。请稍后重试或联系管理员。".to_string()
        } else {
            format!("连接池错误: {}", err_str)
        };

        AppError::new(
            actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
            error_codes::DB_CONNECTION_ERROR,
            "数据库连接失败",
        )
        .with_details(details)
    }
}

/// 从 bcrypt 错误自动转换
///
/// 区分无效哈希格式和其他加密错误。
impl From<bcrypt::BcryptError> for AppError {
    fn from(err: bcrypt::BcryptError) -> Self {
        let err_str = format!("{:?}", err);
        tracing::error!(error = %err_str, "密码加密错误");

        let details = match err {
            bcrypt::BcryptError::InvalidHash(_) => {
                "密码哈希格式无效，可能是数据库中的密码数据已损坏".to_string()
            }
            bcrypt::BcryptError::InvalidCost(_) => {
                "bcrypt cost 参数无效".to_string()
            }
            _ => format!("加密操作失败: {}", err_str),
        };

        AppError::new(
            actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
            error_codes::INTERNAL_CRYPTO_ERROR,
            "密码处理失败",
        )
        .with_details(details)
    }
}

/// 从 JWT 错误自动转换
///
/// 区分 Token 过期、签名无效、格式错误等不同场景，
/// 返回对应的错误码，帮助前端做精确处理（如过期时自动刷新）。
impl From<jsonwebtoken::errors::Error> for AppError {
    fn from(err: jsonwebtoken::errors::Error) -> Self {
        use jsonwebtoken::errors::ErrorKind;

        let (error_code, message, details) = match err.kind() {
            ErrorKind::ExpiredSignature => {
                tracing::info!("JWT Token 已过期");
                (
                    error_codes::AUTH_TOKEN_EXPIRED,
                    "认证令牌已过期，请重新登录",
                    "Token 的 exp 字段已超过当前时间".to_string(),
                )
            }
            ErrorKind::InvalidSignature => {
                tracing::warn!("JWT 签名验证失败，可能存在伪造 Token");
                (
                    error_codes::AUTH_TOKEN_INVALID,
                    "认证令牌签名无效",
                    "HMAC-SHA256 签名验证失败".to_string(),
                )
            }
            ErrorKind::InvalidToken => {
                tracing::warn!("JWT Token 格式错误");
                (
                    error_codes::AUTH_TOKEN_INVALID,
                    "认证令牌格式错误",
                    "Token 不是有效的 JWT 格式（header.payload.signature）".to_string(),
                )
            }
            ErrorKind::InvalidIssuer
            | ErrorKind::InvalidAudience
            | ErrorKind::InvalidSubject => {
                tracing::warn!("JWT Claims 验证失败: {:?}", err.kind());
                (
                    error_codes::AUTH_TOKEN_INVALID,
                    "认证令牌声明无效",
                    format!("Claims 验证失败: {:?}", err.kind()),
                )
            }
            _ => {
                tracing::error!("JWT 未知错误: {:?}", err);
                (
                    error_codes::AUTH_TOKEN_INVALID,
                    "认证令牌无效",
                    format!("JWT 错误: {:?}", err.kind()),
                )
            }
        };

        AppError::new(actix_web::http::StatusCode::UNAUTHORIZED, error_code, message)
            .with_details(details)
    }
}

/// 应用结果类型别名，简化所有 Service 和 Handler 的返回类型
pub type AppResult<T> = Result<T, AppError>;
