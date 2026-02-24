use actix_web::{web, HttpRequest, HttpResponse};

use crate::config::Config;
use crate::db::DbPool;
use crate::errors::{AppError, AppResult};
use crate::handlers::auth_handler::{require_admin, require_auth};
use crate::models::post::{CreatePostRequest, PostQuery, UpdatePostRequest};
use crate::services::post_service;

pub async fn list_posts(
    pool: web::Data<DbPool>,
    query: web::Query<PostQuery>,
) -> AppResult<HttpResponse> {
    let result = post_service::list_posts(&pool, &query)?;
    Ok(HttpResponse::Ok().json(result))
}

pub async fn get_post(
    pool: web::Data<DbPool>,
    path: web::Path<String>,
) -> AppResult<HttpResponse> {
    let slug = path.into_inner();
    let post = post_service::get_post_by_slug(&pool, &slug)?;
    Ok(HttpResponse::Ok().json(post))
}

pub async fn get_post_by_id(
    pool: web::Data<DbPool>,
    path: web::Path<i32>,
) -> AppResult<HttpResponse> {
    let post_id = path.into_inner();
    let post = post_service::get_post_by_id(&pool, post_id)?;
    Ok(HttpResponse::Ok().json(post))
}

pub async fn create_post(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    body: web::Json<CreatePostRequest>,
) -> AppResult<HttpResponse> {
    let claims = require_auth(&req, &config)?;
    let post = post_service::create_post(&pool, claims.sub, &body)?;
    Ok(HttpResponse::Created().json(post))
}

pub async fn update_post(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    path: web::Path<i32>,
    body: web::Json<UpdatePostRequest>,
) -> AppResult<HttpResponse> {
    let claims = require_auth(&req, &config)?;
    let post_id = path.into_inner();

    // 检查是否为作者或管理员
    let existing = post_service::get_post_by_id(&pool, post_id)?;
    if existing.author.id != claims.sub && claims.role != "admin" {
        return Err(AppError::Forbidden("无权编辑此文章".to_string()));
    }

    let post = post_service::update_post(&pool, post_id, &body)?;
    Ok(HttpResponse::Ok().json(post))
}

pub async fn delete_post(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    path: web::Path<i32>,
) -> AppResult<HttpResponse> {
    let claims = require_auth(&req, &config)?;
    let post_id = path.into_inner();

    let existing = post_service::get_post_by_id(&pool, post_id)?;
    if existing.author.id != claims.sub && claims.role != "admin" {
        return Err(AppError::Forbidden("无权删除此文章".to_string()));
    }

    post_service::delete_post(&pool, post_id)?;
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "message": "文章已删除"
    })))
}

pub async fn search_posts(
    pool: web::Data<DbPool>,
    query: web::Query<PostQuery>,
) -> AppResult<HttpResponse> {
    let mut search_query = query.into_inner();
    // Only show published posts in search
    if search_query.status.is_none() {
        search_query.status = Some("published".to_string());
    }
    let result = post_service::list_posts(&pool, &search_query)?;
    Ok(HttpResponse::Ok().json(result))
}

// Admin: list all posts including drafts
pub async fn admin_list_posts(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    query: web::Query<PostQuery>,
) -> AppResult<HttpResponse> {
    require_admin(&req, &config)?;
    let result = post_service::list_posts(&pool, &query)?;
    Ok(HttpResponse::Ok().json(result))
}
