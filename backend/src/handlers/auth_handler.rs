use actix_web::{web, HttpRequest, HttpResponse};
use validator::Validate;

use crate::config::Config;
use crate::db::DbPool;
use crate::errors::{AppError, AppResult};
use crate::middleware::auth::{validate_token, Claims};
use crate::models::user::{LoginRequest, RegisterRequest};
use crate::services::auth_service;

fn extract_claims(req: &HttpRequest, config: &Config) -> AppResult<Claims> {
    let auth_header = req
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "));

    let token = match auth_header {
        Some(t) => t.to_string(),
        None => req
            .cookie("token")
            .map(|c| c.value().to_string())
            .ok_or_else(|| AppError::Unauthorized("未提供认证令牌".to_string()))?,
    };

    validate_token(&token, &config.jwt_secret).map_err(|_| {
        AppError::Unauthorized("令牌无效或已过期".to_string())
    })
}

pub async fn register(
    pool: web::Data<DbPool>,
    body: web::Json<RegisterRequest>,
) -> AppResult<HttpResponse> {
    body.validate()
        .map_err(|e| AppError::ValidationError(e.to_string()))?;

    let user = auth_service::register(&pool, &body)?;
    Ok(HttpResponse::Created().json(serde_json::json!({
        "message": "注册成功",
        "user": user
    })))
}

pub async fn login(
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    body: web::Json<LoginRequest>,
) -> AppResult<HttpResponse> {
    let auth_response = auth_service::login(&pool, &body, &config)?;

    Ok(HttpResponse::Ok()
        .cookie(
            actix_web::cookie::Cookie::build("token", &auth_response.token)
                .path("/")
                .http_only(true)
                .finish(),
        )
        .json(serde_json::json!({
            "message": "登录成功",
            "token": auth_response.token,
            "user": auth_response.user
        })))
}

pub async fn logout() -> AppResult<HttpResponse> {
    Ok(HttpResponse::Ok()
        .cookie(
            actix_web::cookie::Cookie::build("token", "")
                .path("/")
                .http_only(true)
                .max_age(actix_web::cookie::time::Duration::seconds(0))
                .finish(),
        )
        .json(serde_json::json!({
            "message": "退出成功"
        })))
}

pub async fn me(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
) -> AppResult<HttpResponse> {
    let claims = extract_claims(&req, &config)?;
    let user = auth_service::get_current_user(&pool, claims.sub)?;
    Ok(HttpResponse::Ok().json(user))
}

// Helper function used by other handlers
pub fn require_auth(req: &HttpRequest, config: &Config) -> AppResult<Claims> {
    extract_claims(req, config)
}

pub fn require_admin(req: &HttpRequest, config: &Config) -> AppResult<Claims> {
    let claims = extract_claims(req, config)?;
    if claims.role != "admin" {
        return Err(AppError::Forbidden("需要管理员权限".to_string()));
    }
    Ok(claims)
}
