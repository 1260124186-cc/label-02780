use actix_web::{web, HttpRequest, HttpResponse};
use chrono::Utc;
use diesel::prelude::*;

use crate::config::Config;
use crate::db::DbPool;
use crate::errors::AppResult;
use crate::handlers::auth_handler::require_admin;
use crate::handlers::user_handler::PaginationQuery;
use crate::models::site_config::UpdateSiteConfigRequest;
use crate::schema::site_configs;
use crate::services::{comment_service, stats_service};

pub async fn dashboard_stats(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
) -> AppResult<HttpResponse> {
    require_admin(&req, &config)?;
    let stats = stats_service::get_dashboard_stats(&pool)?;
    Ok(HttpResponse::Ok().json(stats))
}

pub async fn get_configs(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
) -> AppResult<HttpResponse> {
    require_admin(&req, &config)?;
    let mut conn = pool.get()?;
    let configs = site_configs::table
        .load::<crate::models::site_config::SiteConfig>(&mut conn)?;
    Ok(HttpResponse::Ok().json(configs))
}

pub async fn update_configs(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    body: web::Json<UpdateSiteConfigRequest>,
) -> AppResult<HttpResponse> {
    require_admin(&req, &config)?;
    let mut conn = pool.get()?;

    for item in &body.configs {
        diesel::update(site_configs::table.filter(site_configs::key.eq(&item.key)))
            .set((
                site_configs::value.eq(&item.value),
                site_configs::updated_at.eq(Utc::now().naive_utc()),
            ))
            .execute(&mut conn)?;
    }

    let configs = site_configs::table
        .load::<crate::models::site_config::SiteConfig>(&mut conn)?;
    Ok(HttpResponse::Ok().json(configs))
}

pub async fn admin_list_comments(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    query: web::Query<PaginationQuery>,
) -> AppResult<HttpResponse> {
    require_admin(&req, &config)?;
    let page = query.page.unwrap_or(1);
    let per_page = query.per_page.unwrap_or(20);
    let (comments, total) = comment_service::list_all_comments(&pool, page, per_page)?;
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "comments": comments,
        "total": total,
        "page": page,
        "per_page": per_page
    })))
}
