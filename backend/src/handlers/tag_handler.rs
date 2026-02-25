//! 标签控制器模块
//!
//! 提供标签的 CRUD HTTP 端点。列表查询公开，创建/删除需要管理员权限。

use actix_web::{web, HttpRequest, HttpResponse};

use crate::config::Config;
use crate::db::DbPool;
use crate::errors::AppResult;
use crate::handlers::auth_handler::require_admin;
use crate::services::tag_service;

/// 创建标签的请求体
#[derive(serde::Deserialize)]
pub struct CreateTagRequest {
    pub name: String,
}

/// GET /api/tags — 获取所有标签（公开）
pub async fn list_tags(pool: web::Data<DbPool>) -> AppResult<HttpResponse> {
    let tags = tag_service::list_tags(&pool)?;
    Ok(HttpResponse::Ok().json(tags))
}

/// POST /api/tags — 创建标签（管理员）
pub async fn create_tag(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    body: web::Json<CreateTagRequest>,
) -> AppResult<HttpResponse> {
    require_admin(&req, &config)?;
    let tag = tag_service::create_tag(&pool, &body.name, None)?;
    Ok(HttpResponse::Created().json(tag))
}

/// DELETE /api/tags/{id} — 删除标签（管理员）
pub async fn delete_tag(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    path: web::Path<i32>,
) -> AppResult<HttpResponse> {
    require_admin(&req, &config)?;
    let tag_id = path.into_inner();
    tag_service::delete_tag(&pool, tag_id, None)?;
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "message": "标签已删除"
    })))
}
