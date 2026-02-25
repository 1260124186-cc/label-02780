//! RustBlog — 基于 Rust 的全功能博客系统
//!
//! 技术栈：Actix-web + Diesel ORM + PostgreSQL + Tera 模板 + Tailwind CSS
//!
//! 架构：
//! - 博客前台：Tera SSR 服务端渲染（SEO 友好）
//! - 管理后台：原生 HTML/JS SPA（通过 Nginx 提供静态文件）
//! - REST API：统一的 JSON API，供前台和后台共用
//!
//! 可扩展性设计：
//! - Repository trait 抽象层：解耦业务逻辑与数据访问
//! - 事件总线（Event Bus）：发布/订阅模式，模块间松耦合
//! - 模块化路由注册：每个功能模块自注册路由
//! - Feature Flags：运行时功能开关
//! - AppState 统一状态管理：集中管理所有共享资源
//!
//! 启动流程：
//! 1. 初始化 tracing 日志系统
//! 2. 从环境变量加载配置
//! 3. 创建数据库连接池
//! 4. 初始化 AppState（缓存、事件总线、Feature Flags）
//! 5. 初始化 Tera 模板引擎
//! 6. 配置安全中间件（CORS、Rate Limiting、Security Headers）
//! 7. 注册模块化路由（API + SSR 页面 + 静态文件）
//! 8. 启动 HTTP 服务器

use actix_cors::Cors;
use actix_files as fs;
use actix_web::{middleware as actix_middleware, web, App, HttpServer};
use tera::Tera;
use tracing_subscriber::EnvFilter;

mod app_state;
mod config;
mod db;
mod errors;
mod handlers;
mod middleware;
mod models;
mod routes;
mod schema;
mod services;
mod traits;
mod utils;

use app_state::AppState;
use config::Config;
use middleware::rate_limit::RateLimiter;
use middleware::security_headers::SecurityHeaders;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // 初始化结构化日志，日志级别通过 RUST_LOG 环境变量控制
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    // 加载配置（从 .env 文件和环境变量）
    let config = Config::from_env();
    // 创建数据库连接池
    let pool = db::establish_connection_pool(&config.database_url);

    // 初始化 Tera 模板引擎，加载 templates/ 目录下所有模板文件
    let tera = Tera::new("templates/**/*").expect("Failed to initialize Tera templates");

    let bind_addr = format!("{}:{}", config.server_host, config.server_port);
    tracing::info!("Starting server at http://{}", bind_addr);

    // 安全配置日志
    tracing::info!(
        rate_limit = config.rate_limit_per_minute,
        login_rate_limit = config.login_rate_limit_per_minute,
        max_body_size = config.max_request_body_size,
        secure_cookies = config.secure_cookies,
        cors_origins = ?config.cors_allowed_origins,
        "安全配置已加载"
    );

    // 初始化统一应用状态（包含连接池、缓存、事件总线、Feature Flags）
    let app_state = AppState::new(config.clone(), pool);

    // 输出 Feature Flags 状态
    let features = app_state.features.all();
    tracing::info!(features = ?features, "Feature Flags 已加载");

    let config_data = config.clone();

    HttpServer::new(move || {
        // ===== CORS 配置 =====
        let cors = if config_data.cors_allowed_origins.is_empty() {
            tracing::debug!("CORS: 开发模式，允许所有来源");
            Cors::default()
                .allow_any_origin()
                .allow_any_method()
                .allow_any_header()
                .supports_credentials()
                .max_age(3600)
        } else {
            let mut cors = Cors::default()
                .allowed_methods(vec!["GET", "POST", "PUT", "DELETE", "OPTIONS"])
                .allowed_headers(vec![
                    actix_web::http::header::AUTHORIZATION,
                    actix_web::http::header::CONTENT_TYPE,
                    actix_web::http::header::ACCEPT,
                ])
                .supports_credentials()
                .max_age(3600);
            for origin in &config_data.cors_allowed_origins {
                cors = cors.allowed_origin(origin);
            }
            cors
        };

        App::new()
            // ===== 安全中间件 =====
            .wrap(SecurityHeaders::default())
            .wrap(RateLimiter::new(config_data.rate_limit_per_minute))
            .wrap(cors)
            .wrap(actix_middleware::Logger::default())
            .wrap(tracing_actix_web::TracingLogger::default())
            // ===== 请求体大小限制 =====
            .app_data(web::JsonConfig::default()
                .limit(config_data.max_request_body_size)
                .error_handler(|err, _req| {
                    let detail = format!("{}", err);
                    actix_web::error::InternalError::from_response(
                        err,
                        actix_web::HttpResponse::PayloadTooLarge().json(serde_json::json!({
                            "code": 413,
                            "error_code": "VALIDATION_6003",
                            "message": "请求体过大",
                            "details": detail
                        })),
                    ).into()
                })
            )
            // ===== 统一应用状态注入 =====
            .app_data(web::Data::new(app_state.clone()))
            // ===== 向后兼容：保留独立的 Data 注入（现有 handler 依赖） =====
            .app_data(web::Data::new(app_state.pool.clone()))
            .app_data(web::Data::new(app_state.config.clone()))
            .app_data(web::Data::new(tera.clone()))
            .app_data(web::Data::new(app_state.login_limiter.clone()))
            .app_data(web::Data::new(app_state.category_cache.clone()))
            .app_data(web::Data::new(app_state.tag_cache.clone()))
            .app_data(web::Data::new(app_state.stats_cache.clone()))
            // ===== 静态文件服务 =====
            .service(fs::Files::new("/static", "static").show_files_listing())
            // ===== 模块化 API 路由注册 =====
            .service(
                web::scope("/api")
                    .configure(routes::configure_all_routes)
            )
            // ===== SSR 页面路由 =====
            .configure(routes::configure_page_routes)
    })
    .bind(&bind_addr)?
    .run()
    .await
}
