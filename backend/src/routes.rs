//! 路由模块化注册模块
//!
//! 将路由注册从 main.rs 中解耦，每个功能模块定义自己的路由配置函数。
//! main.rs 只需调用 `configure_routes()` 即可注册所有路由。
//!
//! 扩展新模块时，只需：
//! 1. 创建新的 handler 模块
//! 2. 在此文件中添加对应的 `configure_xxx_routes` 函数
//! 3. 在 `configure_all_routes` 中调用它
//!
//! 无需修改 main.rs。

use actix_web::web;

use crate::handlers::*;

/// 注册所有 API 路由
///
/// 在 main.rs 中通过 `web::scope("/api").configure(routes::configure_all_routes)` 调用。
pub fn configure_all_routes(cfg: &mut web::ServiceConfig) {
    cfg
        .service(
            web::scope("/auth")
                .configure(configure_auth_routes)
        )
        .service(
            web::scope("/users")
                .configure(configure_user_routes)
        )
        .service(
            web::scope("/posts")
                .configure(configure_post_routes)
        )
        .service(
            web::scope("/categories")
                .configure(configure_category_routes)
        )
        .service(
            web::scope("/tags")
                .configure(configure_tag_routes)
        )
        .service(
            web::scope("/comments")
                .configure(configure_comment_routes)
        )
        .service(
            web::scope("/admin")
                .configure(configure_admin_routes)
        );

    // 文章评论的嵌套路由（/api/posts/{id}/comments）
    cfg.route(
        "/posts/{id}/comments",
        web::get().to(comment_handler::list_comments),
    );
    cfg.route(
        "/posts/{id}/comments",
        web::post().to(comment_handler::create_comment),
    );
}

/// 认证路由
fn configure_auth_routes(cfg: &mut web::ServiceConfig) {
    cfg
        .route("/register", web::post().to(auth_handler::register))
        .route("/login", web::post().to(auth_handler::login))
        .route("/logout", web::post().to(auth_handler::logout))
        .route("/me", web::get().to(auth_handler::me));
}

/// 用户管理路由
fn configure_user_routes(cfg: &mut web::ServiceConfig) {
    cfg
        .route("", web::get().to(user_handler::list_users))
        .route("/profile", web::put().to(user_handler::update_profile))
        .route("/{id}", web::get().to(user_handler::get_user))
        .route("/{id}", web::put().to(user_handler::update_user))
        .route("/{id}/toggle", web::put().to(user_handler::toggle_user));
}

/// 文章路由
fn configure_post_routes(cfg: &mut web::ServiceConfig) {
    cfg
        .route("", web::get().to(post_handler::list_posts))
        .route("/search", web::get().to(post_handler::search_posts))
        .route("", web::post().to(post_handler::create_post))
        .route("/{slug}", web::get().to(post_handler::get_post))
        .route("/{id}", web::put().to(post_handler::update_post))
        .route("/{id}", web::delete().to(post_handler::delete_post));
}

/// 分类路由
fn configure_category_routes(cfg: &mut web::ServiceConfig) {
    cfg
        .route("", web::get().to(category_handler::list_categories))
        .route("", web::post().to(category_handler::create_category))
        .route("/{id}", web::put().to(category_handler::update_category))
        .route("/{id}", web::delete().to(category_handler::delete_category));
}

/// 标签路由
fn configure_tag_routes(cfg: &mut web::ServiceConfig) {
    cfg
        .route("", web::get().to(tag_handler::list_tags))
        .route("", web::post().to(tag_handler::create_tag))
        .route("/{id}", web::delete().to(tag_handler::delete_tag));
}

/// 评论管理路由（审核/删除）
fn configure_comment_routes(cfg: &mut web::ServiceConfig) {
    cfg
        .route("/{id}/approve", web::put().to(comment_handler::approve_comment))
        .route("/{id}/reject", web::put().to(comment_handler::reject_comment))
        .route("/{id}", web::delete().to(comment_handler::delete_comment));
}

/// 管理后台路由
fn configure_admin_routes(cfg: &mut web::ServiceConfig) {
    cfg
        .route("/stats", web::get().to(admin_handler::dashboard_stats))
        .route("/configs", web::get().to(admin_handler::get_configs))
        .route("/configs", web::put().to(admin_handler::update_configs))
        .route("/posts", web::get().to(post_handler::admin_list_posts))
        .route("/posts/{id}", web::get().to(post_handler::get_post_by_id))
        .route("/comments", web::get().to(admin_handler::admin_list_comments));
}

/// 注册 SSR 页面路由
pub fn configure_page_routes(cfg: &mut web::ServiceConfig) {
    cfg
        .route("/", web::get().to(page_handler::index))
        .route("/post/{slug}", web::get().to(page_handler::post_detail))
        .route("/search", web::get().to(page_handler::search_page))
        .route("/login", web::get().to(page_handler::login_page))
        .route("/register", web::get().to(page_handler::register_page));
}
