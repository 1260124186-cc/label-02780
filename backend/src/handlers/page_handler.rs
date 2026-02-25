//! SSR 页面控制器模块
//!
//! 负责博客前台的服务端渲染（Server-Side Rendering），使用 Tera 模板引擎。
//! 所有页面共享 `get_base_context()` 提供的公共上下文数据。

use actix_web::{web, HttpRequest, HttpResponse};
use tera::{Context, Tera};

use crate::config::Config;
use crate::db::DbPool;
use crate::errors::{AppError, AppResult};
use crate::middleware::auth::validate_token;
use crate::models::category::Category;
use crate::models::post::PostQuery;
use crate::models::tag::Tag;
use crate::services::{category_service, comment_service, post_service, tag_service};
use crate::utils::cache::AppCache;

/// 构建所有页面共享的基础模板上下文
///
/// 注入数据：
/// - `site_name` / `site_url` — 站点基本信息
/// - `current_user` — 当前登录用户信息（如已登录）
/// - `is_logged_in` / `is_admin` — 登录状态和角色标识
///
/// Token 从 Authorization 头或 Cookie 中提取，验证成功后注入用户信息。
fn get_base_context(req: &HttpRequest, config: &Config, _pool: &DbPool) -> Context {
    let mut ctx = Context::new();
    ctx.insert("site_name", &config.site_name);
    ctx.insert("site_url", &config.site_url);
    ctx.insert("current_page", &"");

    // 尝试从请求中提取 Token，验证后注入用户信息到模板上下文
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

/// 从请求中提取当前登录用户的 ID（用于评论可见性控制）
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

/// 渲染 Tera 模板并返回 HTML 响应
fn render_template(tmpl: &Tera, name: &str, ctx: &Context) -> AppResult<HttpResponse> {
    let body = tmpl
        .render(name, ctx)
        .map_err(|e| AppError::template_error(format!("模板 '{}' 渲染失败: {}", name, e)))?;
    Ok(HttpResponse::Ok().content_type("text/html").body(body))
}

// ===== 博客前台页面 =====

/// GET / — 博客首页
///
/// 展示文章列表（仅已发布），支持分类和标签筛选。
/// 同时加载分类和标签列表用于侧边栏导航。
pub async fn index(
    req: HttpRequest,
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    tmpl: web::Data<Tera>,
    query: web::Query<PostQuery>,
    category_cache: web::Data<AppCache<Vec<Category>>>,
    tag_cache: web::Data<AppCache<Vec<Tag>>>,
) -> AppResult<HttpResponse> {
    let mut ctx = get_base_context(&req, &config, &pool);
    ctx.insert("current_page", &"home");

    let mut post_query = query.into_inner();
    let active_category_id = post_query.category_id.unwrap_or(0);
    let active_tag_id = post_query.tag_id.unwrap_or(0);
    post_query.status = Some("published".to_string());
    let posts = post_service::list_posts(&pool, &post_query)?;
    // 使用缓存版本查询分类和标签（首页高频访问，缓存效果显著）
    let categories = category_service::list_categories_cached(&pool, &category_cache)?;
    let tags = tag_service::list_tags_cached(&pool, &tag_cache)?;

    ctx.insert("posts", &posts);
    ctx.insert("categories", &categories);
    ctx.insert("tags", &tags);
    ctx.insert("active_category_id", &active_category_id);
    ctx.insert("active_tag_id", &active_tag_id);

    render_template(&tmpl, "blog/index.html", &ctx)
}

/// 文章详情页查询参数
#[derive(serde::Deserialize)]
pub struct PostDetailQuery {
    /// 来源页面标识（如 "search"），用于显示不同的返回按钮
    pub from: Option<String>,
}

/// GET /post/{slug} — 文章详情页
///
/// 根据 slug 获取文章内容和评论列表。
/// 评论可见性根据当前用户登录状态动态调整。
/// 支持 `?from=search` 参数，显示"返回搜索"而非"返回首页"。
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

/// GET /search — 搜索页面
///
/// 搜索仅在已发布文章中进行（自动设置 status=published）。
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

// ===== 认证页面 =====

/// GET /login — 登录页面
pub async fn login_page(
    req: HttpRequest,
    config: web::Data<Config>,
    pool: web::Data<DbPool>,
    tmpl: web::Data<Tera>,
) -> AppResult<HttpResponse> {
    let ctx = get_base_context(&req, &config, &pool);
    render_template(&tmpl, "auth/login.html", &ctx)
}

/// GET /register — 注册页面
pub async fn register_page(
    req: HttpRequest,
    config: web::Data<Config>,
    pool: web::Data<DbPool>,
    tmpl: web::Data<Tera>,
) -> AppResult<HttpResponse> {
    let ctx = get_base_context(&req, &config, &pool);
    render_template(&tmpl, "auth/register.html", &ctx)
}
