use actix_web::{web, HttpRequest, HttpResponse};

use crate::config::Config;
use crate::db::DbPool;
use crate::errors::AppResult;
use crate::handlers::auth_handler::{require_admin, require_auth};
use crate::models::comment::CreateCommentRequest;
use crate::services::comment_service;

pub async fn list_comments(
    pool: web::Data<DbPool>,
    path: web::Path<i32>,
) -> AppResult<HttpResponse> {
    let post_id = path.into_inner();
    let comments = comment_service::list_comments_for_post(&pool, post_id, false, None)?;
    Ok(HttpResponse::Ok().json(comments))
}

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
