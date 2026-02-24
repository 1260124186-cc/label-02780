use actix_web::{web, HttpRequest, HttpResponse};
use tera::{Context, Tera};

use crate::config::Config;
use crate::db::DbPool;
use crate::errors::{AppError, AppResult};
use crate::middleware::auth::validate_token;
use crate::models::post::PostQuery;
use crate::services::{category_service, comment_service, post_service, tag_service};

fn get_base_context(req: &HttpRequest, config: &Config, _pool: &DbPool) -> Context {
    let mut ctx = Context::new();
    ctx.insert("site_name", &config.site_name);
    ctx.insert("site_url", &config.site_url);
    ctx.insert("current_page", &"");

    let token = req
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "))
        .map(|s| s.to_string())
        .or_else(|| req.cookie("token").map(|c| c.value().to_string()));

    if let Some(token) = token {
        if let Ok(claims) = validate_token(&token, &config.jwt_secret) {
            ctx.insert("current_user", &serde_json::json!({
                "id": claims.sub,
                "username": claims.username,
                "role": claims.role,
            }));
            ctx.insert("is_logged_in", &true);
            ctx.insert("is_admin", &(claims.role == "admin"));
        }
    }

    ctx
}

fn get_current_user_id(req: &HttpRequest, config: &Config) -> Option<i32> {
    let token = req
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "))
        .map(|s| s.to_string())
        .or_else(|| req.cookie("token").map(|c| c.value().to_string()));

    token.and_then(|t| validate_token(&t, &config.jwt_secret).ok().map(|c| c.sub))
}

fn render_template(tmpl: &Tera, name: &str, ctx: &Context) -> AppResult<HttpResponse> {
    let body = tmpl
        .render(name, ctx)
        .map_err(|e| AppError::InternalError(format!("模板渲染错误: {}", e)))?;
    Ok(HttpResponse::Ok().content_type("text/html").body(body))
}

// ===== Blog Frontend Pages =====

pub async fn index(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    tmpl: web::Data<Tera>,
    query: web::Query<PostQuery>,
) -> AppResult<HttpResponse> {
    let mut ctx = get_base_context(&req, &config, &pool);
    ctx.insert("current_page", &"home");

    let mut post_query = query.into_inner();
    let active_category_id = post_query.category_id.unwrap_or(0);
    let active_tag_id = post_query.tag_id.unwrap_or(0);
    post_query.status = Some("published".to_string());
    let posts = post_service::list_posts(&pool, &post_query)?;
    let categories = category_service::list_categories(&pool)?;
    let tags = tag_service::list_tags(&pool)?;

    ctx.insert("posts", &posts);
    ctx.insert("categories", &categories);
    ctx.insert("tags", &tags);
    ctx.insert("active_category_id", &active_category_id);
    ctx.insert("active_tag_id", &active_tag_id);

    render_template(&tmpl, "blog/index.html", &ctx)
}

#[derive(serde::Deserialize)]
pub struct PostDetailQuery {
    pub from: Option<String>,
}

pub async fn post_detail(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    tmpl: web::Data<Tera>,
    path: web::Path<String>,
    query: web::Query<PostDetailQuery>,
) -> AppResult<HttpResponse> {
    let mut ctx = get_base_context(&req, &config, &pool);
    let from = query.from.clone().unwrap_or_default();
    if from == "search" {
        ctx.insert("current_page", &"search");
        ctx.insert("back_url", &"/search");
        ctx.insert("back_text", &"返回搜索");
    } else {
        ctx.insert("current_page", &"home");
        ctx.insert("back_url", &"/");
        ctx.insert("back_text", &"返回首页");
    }
    let slug = path.into_inner();

    let post = post_service::get_post_by_slug(&pool, &slug)?;

    // 获取当前登录用户 ID，用于显示自己的待审核评论
    let current_user_id = get_current_user_id(&req, &config);
    let comments = comment_service::list_comments_for_post(&pool, post.id, false, current_user_id)?;

    ctx.insert("post", &post);
    ctx.insert("comments", &comments);

    render_template(&tmpl, "blog/post.html", &ctx)
}

pub async fn search_page(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    tmpl: web::Data<Tera>,
    query: web::Query<PostQuery>,
) -> AppResult<HttpResponse> {
    let mut ctx = get_base_context(&req, &config, &pool);
    ctx.insert("current_page", &"search");

    let mut search_query = query.into_inner();
    search_query.status = Some("published".to_string());
    let posts = post_service::list_posts(&pool, &search_query)?;

    ctx.insert("posts", &posts);
    ctx.insert("search", &search_query.search.unwrap_or_default());

    render_template(&tmpl, "blog/search.html", &ctx)
}

// ===== Auth Pages =====

pub async fn login_page(
    req: HttpRequest,
    config: web::Data<Config>,
    pool: web::Data<DbPool>,
    tmpl: web::Data<Tera>,
) -> AppResult<HttpResponse> {
    let ctx = get_base_context(&req, &config, &pool);
    render_template(&tmpl, "auth/login.html", &ctx)
}

pub async fn register_page(
    req: HttpRequest,
    config: web::Data<Config>,
    pool: web::Data<DbPool>,
    tmpl: web::Data<Tera>,
) -> AppResult<HttpResponse> {
    let ctx = get_base_context(&req, &config, &pool);
    render_template(&tmpl, "auth/register.html", &ctx)
}
