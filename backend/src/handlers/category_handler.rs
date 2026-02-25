//! 分类控制器模块
//!
//! 提供分类的 CRUD HTTP 端点。列表查询公开，创建/更新/删除需要管理员权限。

use actix_web::{web, HttpRequest, HttpResponse};

use crate::config::Config;
use crate::db::DbPool;
use crate::errors::AppResult;
use crate::handlers::auth_handler::require_admin;
use crate::models::category::{NewCategory, UpdateCategory};
use crate::services::category_service;

/// GET /api/categories — 获取所有分类（公开）
pub async fn list_categories(pool: web::Data<DbPool>) -> AppResult<HttpResponse> {
    let categories = category_service::list_categories(&pool)?;
    Ok(HttpResponse::Ok().json(categories))
}

/// POST /api/categories — 创建分类（管理员）
pub async fn create_category(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    body: web::Json<NewCategory>,
) -> AppResult<HttpResponse> {
    require_admin(&req, &config)?;
    let category = category_service::create_category(&pool, &body.name, body.description.clone(), None)?;
    Ok(HttpResponse::Created().json(category))
}

/// PUT /api/categories/{id} — 更新分类（管理员）
pub async fn update_category(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    path: web::Path<i32>,
    body: web::Json<UpdateCategory>,
) -> AppResult<HttpResponse> {
    require_admin(&req, &config)?;
    let cat_id = path.into_inner();
    let category = category_service::update_category(&pool, cat_id, &body, None)?;
    Ok(HttpResponse::Ok().json(category))
}

/// DELETE /api/categories/{id} — 删除分类（管理员）
pub async fn delete_category(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    path: web::Path<i32>,
) -> AppResult<HttpResponse> {
    require_admin(&req, &config)?;
    let cat_id = path.into_inner();
    category_service::delete_category(&pool, cat_id, None)?;
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "message": "分类已删除"
    })))
}
