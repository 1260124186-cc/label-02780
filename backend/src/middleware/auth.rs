//! JWT 认证中间件模块
//!
//! 提供 JWT Token 的创建、验证和提取功能。
//! 使用 HMAC-SHA256 算法签名（jsonwebtoken 默认算法）。
//! 每个 Token 包含唯一的 jti（JWT ID），可用于防重放攻击。

use actix_web::{dev::ServiceRequest, HttpMessage};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

/// JWT Token 载荷（Claims）
///
/// 包含用户身份信息和 Token 元数据，签名后嵌入 Token 中。
/// 验证 Token 时自动检查 `exp` 是否过期。
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: i32,        // 用户 ID（subject）
    pub username: String, // 用户名
    pub role: String,     // 角色（"user" 或 "admin"）
    pub exp: usize,       // 过期时间（Unix 时间戳）
    pub iat: usize,       // 签发时间（Unix 时间戳）
    pub jti: String,      // JWT ID（唯一标识，防重放）
}

/// 创建 JWT Token
///
/// 使用 HMAC-SHA256 算法签名，Token 中包含用户 ID、用户名、角色和过期时间。
/// 每个 Token 都有唯一的 jti（JWT ID），可用于服务端黑名单机制。
///
/// # 参数
/// - `expiration_hours` — Token 有效期（小时），普通登录 24h，记住我 168h
pub fn create_token(
    user_id: i32,
    username: &str,
    role: &str,
    secret: &str,
    expiration_hours: i64,
) -> Result<String, jsonwebtoken::errors::Error> {
    let now = Utc::now();
    let claims = Claims {
        sub: user_id,
        username: username.to_string(),
        role: role.to_string(),
        exp: (now + Duration::hours(expiration_hours)).timestamp() as usize,
        iat: now.timestamp() as usize,
        jti: uuid::Uuid::new_v4().to_string(),
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
}

/// 验证并解析 JWT Token
///
/// 验证内容：签名有效性 + 过期时间（exp）。
/// 验证通过返回 Claims，失败返回 jsonwebtoken::Error。
pub fn validate_token(token: &str, secret: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )?;
    Ok(token_data.claims)
}

/// 从 HTTP 请求中提取 JWT Token
///
/// 提取优先级：
/// 1. `Authorization: Bearer <token>` 请求头（API 调用）
/// 2. `Cookie: token=<token>`（浏览器 SSR 页面）
///
/// 未找到 Token 时返回 None。
pub fn extract_token(req: &ServiceRequest) -> Option<String> {
    // 优先从 Authorization 头提取
    if let Some(auth_header) = req.headers().get("Authorization") {
        if let Ok(auth_str) = auth_header.to_str() {
            if auth_str.starts_with("Bearer ") {
                return Some(auth_str[7..].to_string());
            }
        }
    }

    // 回退到 Cookie
    if let Some(cookie) = req.cookie("token") {
        return Some(cookie.value().to_string());
    }

    None
}

/// Extract claims from request extensions (set by middleware or handler)
pub fn get_claims_from_request(req: &actix_web::HttpRequest) -> Option<Claims> {
    req.extensions().get::<Claims>().cloned()
}

/// Check if user has admin role
pub fn is_admin(claims: &Claims) -> bool {
    claims.role == "admin"
}
