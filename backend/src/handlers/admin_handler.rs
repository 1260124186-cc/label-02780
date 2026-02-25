//! 管理后台控制器模块
//!
//! 提供仪表盘统计、站点配置管理和评论管理的 HTTP 端点。
//! 所有端点都需要管理员权限。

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
use crate::utils::cache::AppCache;

/// GET /api/admin/stats — 获取仪表盘统计数据（管理员）
///
/// 使用缓存（TTL 1 分钟）减少聚合查询频率。
pub async fn dashboard_stats(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    stats_cache: web::Data<AppCache<stats_service::DashboardStats>>,
) -> AppResult<HttpResponse> {
    require_admin(&req, &config)?;

    // 优先从缓存读取
    if let Some(cached) = stats_cache.get("dashboard") {
        return Ok(HttpResponse::Ok().json(cached));
    }

    let stats = stats_service::get_dashboard_stats(&pool)?;
    stats_cache.set("dashboard", stats.clone(), None);
    Ok(HttpResponse::Ok().json(stats))
}

/// GET /api/admin/configs — 获取所有站点配置（管理员）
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

/// PUT /api/admin/configs — 批量更新站点配置（管理员）
///
/// 接收一组 key-value 配置项，逐个更新。
/// 只更新已存在的配置项（通过 key 匹配），不会创建新配置。
pub async fn update_configs(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    body: web::Json<UpdateSiteConfigRequest>,
) -> AppResult<HttpResponse> {
    require_admin(&req, &config)?;
    let mut conn = pool.get()?;

    // 逐个更新配置项
    for item in &body.configs {
        diesel::update(site_configs::table.filter(site_configs::key.eq(&item.key)))
            .set((
                site_configs::value.eq(&item.value),
                site_configs::updated_at.eq(Utc::now().naive_utc()),
            ))
            .execute(&mut conn)?;
    }

    // 返回更新后的所有配置
    let configs = site_configs::table
        .load::<crate::models::site_config::SiteConfig>(&mut conn)?;
    Ok(HttpResponse::Ok().json(configs))
}

/// GET /api/admin/comments — 管理员分页查看所有评论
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
