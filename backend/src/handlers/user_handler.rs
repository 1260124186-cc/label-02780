use actix_web::{web, HttpRequest, HttpResponse};

use crate::config::Config;
use crate::db::DbPool;
use crate::errors::AppResult;
use crate::handlers::auth_handler::{require_admin, require_auth};
use crate::models::user::{AdminUpdateUserRequest, UpdateProfileRequest};
use crate::services::user_service;

#[derive(serde::Deserialize)]
pub struct PaginationQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

pub async fn list_users(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    query: web::Query<PaginationQuery>,
) -> AppResult<HttpResponse> {
    require_admin(&req, &config)?;

    let page = query.page.unwrap_or(1);
    let per_page = query.per_page.unwrap_or(20);
    let (users, total) = user_service::list_users(&pool, page, per_page)?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "users": users,
        "total": total,
        "page": page,
        "per_page": per_page
    })))
}

pub async fn get_user(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    path: web::Path<i32>,
) -> AppResult<HttpResponse> {
    require_admin(&req, &config)?;
    let user_id = path.into_inner();
    let user = user_service::get_user(&pool, user_id)?;
    Ok(HttpResponse::Ok().json(user))
}

pub async fn update_user(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    path: web::Path<i32>,
    body: web::Json<AdminUpdateUserRequest>,
) -> AppResult<HttpResponse> {
    require_admin(&req, &config)?;
    let user_id = path.into_inner();
    let user = user_service::update_user(&pool, user_id, &body)?;
    Ok(HttpResponse::Ok().json(user))
}

pub async fn toggle_user(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    path: web::Path<i32>,
) -> AppResult<HttpResponse> {
    require_admin(&req, &config)?;
    let user_id = path.into_inner();
    let user = user_service::toggle_user_active(&pool, user_id)?;
    Ok(HttpResponse::Ok().json(user))
}

pub async fn update_profile(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    body: web::Json<UpdateProfileRequest>,
) -> AppResult<HttpResponse> {
    let claims = require_auth(&req, &config)?;
    let user = user_service::update_profile(&pool, claims.sub, &body)?;
    Ok(HttpResponse::Ok().json(user))
}
