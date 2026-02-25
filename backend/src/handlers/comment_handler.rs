//! 评论控制器模块
//!
//! 处理评论的创建、审核和删除 HTTP 端点。

use actix_web::{web, HttpRequest, HttpResponse};

use crate::config::Config;
use crate::db::DbPool;
use crate::errors::AppResult;
use crate::handlers::auth_handler::{require_admin, require_auth};
use crate::models::comment::CreateCommentRequest;
use crate::services::comment_service;

/// GET /api/posts/{id}/comments — 获取文章评论列表（公开，可见性由 service 层控制）
pub async fn list_comments(
    pool: web::Data<DbPool>,
    path: web::Path<i32>,
) -> AppResult<HttpResponse> {
    let post_id = path.into_inner();
    // include_pending=false, current_user_id=None → 仅返回已审核评论
    let comments = comment_service::list_comments_for_post(&pool, post_id, false, None)?;
    Ok(HttpResponse::Ok().json(comments))
}

/// POST /api/posts/{id}/comments — 发表评论（需要登录）
pub async fn create_comment(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    path: web::Path<i32>,
    body: web::Json<CreateCommentRequest>,
) -> AppResult<HttpResponse> {
    let claims = require_auth(&req, &config)?;
    let post_id = path.into_inner();
    let comment = comment_service::create_comment(&pool, post_id, claims.sub, &body)?;
    Ok(HttpResponse::Created().json(comment))
}

/// PUT /api/comments/{id}/approve — 审核通过评论（管理员）
pub async fn approve_comment(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    path: web::Path<i32>,
) -> AppResult<HttpResponse> {
    require_admin(&req, &config)?;
    let comment_id = path.into_inner();
    comment_service::approve_comment(&pool, comment_id)?;
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "message": "评论已通过"
    })))
}

/// PUT /api/comments/{id}/reject — 审核拒绝评论（管理员）
pub async fn reject_comment(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    path: web::Path<i32>,
) -> AppResult<HttpResponse> {
    require_admin(&req, &config)?;
    let comment_id = path.into_inner();
    comment_service::reject_comment(&pool, comment_id)?;
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "message": "评论已拒绝"
    })))
}

/// DELETE /api/comments/{id} — 删除评论（管理员）
pub async fn delete_comment(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    path: web::Path<i32>,
) -> AppResult<HttpResponse> {
    require_admin(&req, &config)?;
    let comment_id = path.into_inner();
    comment_service::delete_comment(&pool, comment_id)?;
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "message": "评论已删除"
    })))
}
