//! 认证控制器模块
//!
//! 处理用户注册、登录、退出和获取当前用户信息的 HTTP 端点。
//! 同时提供 `require_auth()` 和 `require_admin()` 两个权限检查辅助函数，
//! 被其他 Handler 广泛复用。

use actix_web::{web, HttpRequest, HttpResponse};
use validator::Validate;

use crate::config::Config;
use crate::db::DbPool;
use crate::errors::{AppError, AppResult};
use crate::middleware::auth::{validate_token, Claims};
use crate::models::user::{LoginRequest, RegisterRequest};
use crate::services::auth_service;

/// 从 HTTP 请求中提取并验证 JWT Claims
///
/// Token 提取优先级：
/// 1. `Authorization: Bearer <token>` 请求头（API 调用常用）
/// 2. `Cookie: token=<token>`（浏览器 SSR 页面常用）
///
/// # 错误
/// - `Unauthorized` — 未提供 Token 或 Token 无效/已过期
fn extract_claims(req: &HttpRequest, config: &Config) -> AppResult<Claims> {
    // 优先从 Authorization 头提取
    let auth_header = req
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "));

    // 如果 Header 中没有，尝试从 Cookie 中获取
    let token = match auth_header {
        Some(t) => t.to_string(),
        None => req
            .cookie("token")
            .map(|c| c.value().to_string())
            .ok_or_else(|| AppError::token_missing())?,
    };

    // 验证 Token 签名和有效期（JWT 错误会通过 From<jsonwebtoken::Error> 自动转换，
    // 区分过期、签名无效、格式错误等不同场景）
    Ok(validate_token(&token, &config.jwt_secret)?)
}

/// POST /api/auth/register — 用户注册
///
/// 先通过 validator 进行声明式验证（用户名长度、邮箱格式、密码长度），
/// 再进行密码强度检查（大写字母、数字、特殊字符、弱密码模式），
/// 验证通过后调用 auth_service 完成注册。
pub async fn register(
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    body: web::Json<RegisterRequest>,
) -> AppResult<HttpResponse> {
    body.validate()
        .map_err(|e| AppError::validation_error(e.to_string())
            .with_details(format!("注册参数验证失败: {}", e)))?;

    // 密码强度验证
    let password_check = crate::utils::password::validate_password_strength(&body.password, &config);
    if !password_check.is_valid {
        return Err(AppError::validation_error("密码强度不足")
            .with_details(password_check.errors.join("; ")));
    }

    let auth_response = auth_service::register(&pool, &body, &config)?;

    // 设置 Cookie（与登录一致）
    let mut cookie_builder = actix_web::cookie::Cookie::build("token", &auth_response.token)
        .path("/")
        .http_only(true)
        .same_site(actix_web::cookie::SameSite::Lax);

    if config.secure_cookies {
        cookie_builder = cookie_builder.secure(true);
    }

    Ok(HttpResponse::Created()
        .cookie(cookie_builder.finish())
        .json(serde_json::json!({
            "message": "注册成功",
            "token": auth_response.token,
            "user": auth_response.user
        })))
}

/// POST /api/auth/login — 用户登录
///
/// 登录成功后同时返回 JSON 响应（含 token）和设置 httpOnly Cookie。
/// 双重机制确保 API 调用和浏览器访问都能正常工作。
/// 集成登录频率限制，防止暴力破解攻击。
pub async fn login(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    login_limiter: web::Data<crate::middleware::login_guard::LoginRateLimiter>,
    body: web::Json<LoginRequest>,
) -> AppResult<HttpResponse> {
    // 提取客户端 IP
    let ip = req
        .headers()
        .get("X-Forwarded-For")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| {
            req.peer_addr()
                .map(|addr| addr.ip().to_string())
                .unwrap_or_else(|| "unknown".to_string())
        });

    // 检查登录频率限制
    if let Err((retry_after, message)) = login_limiter.check_login_allowed(&ip) {
        return Ok(HttpResponse::TooManyRequests()
            .insert_header(("Retry-After", retry_after.to_string()))
            .json(serde_json::json!({
                "code": 429,
                "error_code": "AUTH_1008",
                "message": message,
            })));
    }

    // 尝试登录
    let auth_response = match auth_service::login(&pool, &body, &config) {
        Ok(resp) => {
            // 登录成功，清除失败记录
            login_limiter.clear_attempts(&ip);
            resp
        }
        Err(e) => {
            // 登录失败，记录失败次数
            login_limiter.record_failed_attempt(&ip);
            return Err(e);
        }
    };

    // 构建安全 Cookie：
    // - httpOnly: 防止 JavaScript 读取（XSS 防护）
    // - SameSite=Lax: 防止 CSRF 攻击（允许顶级导航携带 Cookie）
    // - Secure: 仅在 HTTPS 下发送（生产环境启用）
    let mut cookie_builder = actix_web::cookie::Cookie::build("token", &auth_response.token)
        .path("/")
        .http_only(true)
        .same_site(actix_web::cookie::SameSite::Lax);

    if config.secure_cookies {
        cookie_builder = cookie_builder.secure(true);
    }

    Ok(HttpResponse::Ok()
        .cookie(cookie_builder.finish())
        .json(serde_json::json!({
            "message": "登录成功",
            "token": auth_response.token,
            "user": auth_response.user
        })))
}

/// POST /api/auth/logout — 退出登录
///
/// 通过设置 Cookie 的 Max-Age 为 0 来清除客户端的 Token Cookie。
/// 注意：JWT 本身是无状态的，服务端不维护 Token 黑名单，
/// 因此已签发的 Token 在过期前仍然有效（客户端应主动删除）。
pub async fn logout(
    config: web::Data<Config>,
) -> AppResult<HttpResponse> {
    let mut cookie_builder = actix_web::cookie::Cookie::build("token", "")
        .path("/")
        .http_only(true)
        .same_site(actix_web::cookie::SameSite::Lax)
        .max_age(actix_web::cookie::time::Duration::seconds(0));

    if config.secure_cookies {
        cookie_builder = cookie_builder.secure(true);
    }

    Ok(HttpResponse::Ok()
        .cookie(cookie_builder.finish())
        .json(serde_json::json!({
            "message": "退出成功"
        })))
}

/// GET /api/auth/me — 获取当前登录用户信息
pub async fn me(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
) -> AppResult<HttpResponse> {
    let claims = extract_claims(&req, &config)?;
    let user = auth_service::get_current_user(&pool, claims.sub)?;
    Ok(HttpResponse::Ok().json(user))
}

/// 权限检查：要求已认证
///
/// 从请求中提取 JWT Claims，验证 Token 有效性。
/// 被 post_handler、comment_handler 等需要登录的端点调用。
///
/// # 返回
/// 成功返回 Claims（包含 user_id、username、role），失败返回 401。
pub fn require_auth(req: &HttpRequest, config: &Config) -> AppResult<Claims> {
    extract_claims(req, config)
}

/// 权限检查：要求管理员
///
/// 在 require_auth 基础上额外检查 role == "admin"。
/// 被 admin_handler、user_handler 等管理员端点调用。
///
/// # 返回
/// 成功返回 Claims，非管理员返回 403 Forbidden。
pub fn require_admin(req: &HttpRequest, config: &Config) -> AppResult<Claims> {
    let claims = extract_claims(req, config)?;
    if claims.role != "admin" {
        return Err(AppError::admin_required()
            .with_details(format!("用户 '{}' (角色: {}) 尝试访问管理员接口", claims.username, claims.role)));
    }
    Ok(claims)
}
