//! 文章控制器模块
//!
//! 处理文章的 CRUD HTTP 端点，包含权限检查（所有权验证）。

use actix_web::{web, HttpRequest, HttpResponse};

use crate::config::Config;
use crate::db::DbPool;
use crate::errors::{AppError, AppResult};
use crate::handlers::auth_handler::{require_admin, require_auth};
use crate::models::post::{CreatePostRequest, PostQuery, UpdatePostRequest};
use crate::services::post_service;

/// GET /api/posts — 公开文章列表（支持分页和多维筛选）
pub async fn list_posts(
    pool: web::Data<DbPool>,
    query: web::Query<PostQuery>,
) -> AppResult<HttpResponse> {
    let result = post_service::list_posts(&pool, &query)?;
    Ok(HttpResponse::Ok().json(result))
}

/// GET /api/posts/{slug} — 通过 slug 获取文章详情（自增浏览量）
pub async fn get_post(
    pool: web::Data<DbPool>,
    path: web::Path<String>,
) -> AppResult<HttpResponse> {
    let slug = path.into_inner();
    let post = post_service::get_post_by_slug(&pool, &slug)?;
    Ok(HttpResponse::Ok().json(post))
}

/// GET /api/admin/posts/{id} — 管理员通过 ID 获取文章详情
pub async fn get_post_by_id(
    pool: web::Data<DbPool>,
    path: web::Path<i32>,
) -> AppResult<HttpResponse> {
    let post_id = path.into_inner();
    let post = post_service::get_post_by_id(&pool, post_id)?;
    Ok(HttpResponse::Ok().json(post))
}

/// POST /api/posts — 创建文章（需要登录）
///
/// 使用 JWT Claims 中的 user_id 作为文章作者。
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

/// PUT /api/posts/{id} — 更新文章（需要登录 + 所有权检查）
///
/// 权限规则：只有文章作者本人或管理员可以编辑文章。
pub async fn update_post(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    path: web::Path<i32>,
    body: web::Json<UpdatePostRequest>,
) -> AppResult<HttpResponse> {
    let claims = require_auth(&req, &config)?;
    let post_id = path.into_inner();

    // 所有权检查：作者本人或管理员才能编辑
    let existing = post_service::get_post_by_id(&pool, post_id)?;
    if existing.author.id != claims.sub && claims.role != "admin" {
        return Err(AppError::permission_denied("无权编辑此文章")
            .with_details(format!(
                "用户 '{}' (ID: {}) 尝试编辑用户 '{}' (ID: {}) 的文章 (ID: {})",
                claims.username, claims.sub, existing.author.username, existing.author.id, post_id
            )));
    }

    let post = post_service::update_post(&pool, post_id, &body)?;
    Ok(HttpResponse::Ok().json(post))
}

/// DELETE /api/posts/{id} — 删除文章（需要登录 + 所有权检查）
///
/// 权限规则：只有文章作者本人或管理员可以删除文章。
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
        return Err(AppError::permission_denied("无权删除此文章")
            .with_details(format!(
                "用户 '{}' (ID: {}) 尝试删除用户 '{}' (ID: {}) 的文章 (ID: {})",
                claims.username, claims.sub, existing.author.username, existing.author.id, post_id
            )));
    }

    post_service::delete_post(&pool, post_id)?;
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "message": "文章已删除"
    })))
}

/// GET /api/posts/search — 搜索文章（仅搜索已发布文章）
pub async fn search_posts(
    pool: web::Data<DbPool>,
    query: web::Query<PostQuery>,
) -> AppResult<HttpResponse> {
    let mut search_query = query.into_inner();
    // 搜索接口默认只返回已发布的文章
    if search_query.status.is_none() {
        search_query.status = Some("published".to_string());
    }
    let result = post_service::list_posts(&pool, &search_query)?;
    Ok(HttpResponse::Ok().json(result))
}

/// GET /api/admin/posts — 管理员文章列表（包含草稿）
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
