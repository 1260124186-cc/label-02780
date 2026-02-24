use actix_web::{web, HttpRequest, HttpResponse};

use crate::config::Config;
use crate::db::DbPool;
use crate::errors::AppResult;
use crate::handlers::auth_handler::require_admin;
use crate::services::tag_service;

#[derive(serde::Deserialize)]
pub struct CreateTagRequest {
    pub name: String,
}

pub async fn list_tags(pool: web::Data<DbPool>) -> AppResult<HttpResponse> {
    let tags = tag_service::list_tags(&pool)?;
    Ok(HttpResponse::Ok().json(tags))
}

pub async fn create_tag(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    body: web::Json<CreateTagRequest>,
) -> AppResult<HttpResponse> {
    require_admin(&req, &config)?;
    let tag = tag_service::create_tag(&pool, &body.name)?;
    Ok(HttpResponse::Created().json(tag))
}

pub async fn delete_tag(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    path: web::Path<i32>,
) -> AppResult<HttpResponse> {
    require_admin(&req, &config)?;
    let tag_id = path.into_inner();
    tag_service::delete_tag(&pool, tag_id)?;
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "message": "标签已删除"
    })))
}
