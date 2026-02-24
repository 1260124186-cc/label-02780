use actix_web::{web, HttpRequest, HttpResponse};

use crate::config::Config;
use crate::db::DbPool;
use crate::errors::AppResult;
use crate::handlers::auth_handler::require_admin;
use crate::models::category::{NewCategory, UpdateCategory};
use crate::services::category_service;

pub async fn list_categories(pool: web::Data<DbPool>) -> AppResult<HttpResponse> {
    let categories = category_service::list_categories(&pool)?;
    Ok(HttpResponse::Ok().json(categories))
}

pub async fn create_category(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    body: web::Json<NewCategory>,
) -> AppResult<HttpResponse> {
    require_admin(&req, &config)?;
    let category = category_service::create_category(&pool, &body.name, body.description.clone())?;
    Ok(HttpResponse::Created().json(category))
}

pub async fn update_category(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    path: web::Path<i32>,
    body: web::Json<UpdateCategory>,
) -> AppResult<HttpResponse> {
    require_admin(&req, &config)?;
    let cat_id = path.into_inner();
    let category = category_service::update_category(&pool, cat_id, &body)?;
    Ok(HttpResponse::Ok().json(category))
}

pub async fn delete_category(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    path: web::Path<i32>,
) -> AppResult<HttpResponse> {
    require_admin(&req, &config)?;
    let cat_id = path.into_inner();
    category_service::delete_category(&pool, cat_id)?;
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "message": "分类已删除"
    })))
}
