use actix_cors::Cors;
use actix_files as fs;
use actix_web::{middleware as actix_middleware, web, App, HttpServer};
use tera::Tera;
use tracing_subscriber::EnvFilter;

mod config;
mod db;
mod errors;
mod handlers;
mod middleware;
mod models;
mod schema;
mod services;
mod utils;

use config::Config;
use handlers::*;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let config = Config::from_env();
    let pool = db::establish_connection_pool(&config.database_url);

    // Initialize Tera templates
    let tera = Tera::new("templates/**/*").expect("Failed to initialize Tera templates");

    let bind_addr = format!("{}:{}", config.server_host, config.server_port);
    tracing::info!("Starting server at http://{}", bind_addr);

    let config_data = config.clone();

    HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header()
            .supports_credentials()
            .max_age(3600);

        App::new()
            .wrap(cors)
            .wrap(actix_middleware::Logger::default())
            .wrap(tracing_actix_web::TracingLogger::default())
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(config_data.clone()))
            .app_data(web::Data::new(tera.clone()))
            // Static files
            .service(fs::Files::new("/static", "static").show_files_listing())
            // API routes
            .service(
                web::scope("/api")
                    // Auth
                    .route("/auth/register", web::post().to(auth_handler::register))
                    .route("/auth/login", web::post().to(auth_handler::login))
                    .route("/auth/logout", web::post().to(auth_handler::logout))
                    .route("/auth/me", web::get().to(auth_handler::me))
                    // Users
                    .route("/users", web::get().to(user_handler::list_users))
                    .route("/users/profile", web::put().to(user_handler::update_profile))
                    .route("/users/{id}", web::get().to(user_handler::get_user))
                    .route("/users/{id}", web::put().to(user_handler::update_user))
                    .route("/users/{id}/toggle", web::put().to(user_handler::toggle_user))
                    // Posts
                    .route("/posts", web::get().to(post_handler::list_posts))
                    .route("/posts/search", web::get().to(post_handler::search_posts))
                    .route("/posts", web::post().to(post_handler::create_post))
                    .route("/posts/{slug}", web::get().to(post_handler::get_post))
                    .route("/posts/{id}", web::put().to(post_handler::update_post))
                    .route("/posts/{id}", web::delete().to(post_handler::delete_post))
                    // Categories
                    .route("/categories", web::get().to(category_handler::list_categories))
                    .route("/categories", web::post().to(category_handler::create_category))
                    .route("/categories/{id}", web::put().to(category_handler::update_category))
                    .route("/categories/{id}", web::delete().to(category_handler::delete_category))
                    // Tags
                    .route("/tags", web::get().to(tag_handler::list_tags))
                    .route("/tags", web::post().to(tag_handler::create_tag))
                    .route("/tags/{id}", web::delete().to(tag_handler::delete_tag))
                    // Comments
                    .route("/posts/{id}/comments", web::get().to(comment_handler::list_comments))
                    .route("/posts/{id}/comments", web::post().to(comment_handler::create_comment))
                    .route("/comments/{id}/approve", web::put().to(comment_handler::approve_comment))
                    .route("/comments/{id}/reject", web::put().to(comment_handler::reject_comment))
                    .route("/comments/{id}", web::delete().to(comment_handler::delete_comment))
                    // Admin
                    .route("/admin/stats", web::get().to(admin_handler::dashboard_stats))
                    .route("/admin/configs", web::get().to(admin_handler::get_configs))
                    .route("/admin/configs", web::put().to(admin_handler::update_configs))
                    .route("/admin/posts", web::get().to(post_handler::admin_list_posts))
                    .route("/admin/posts/{id}", web::get().to(post_handler::get_post_by_id))
                    .route("/admin/comments", web::get().to(admin_handler::admin_list_comments))
            )
            // Blog frontend page routes (SSR)
            .route("/", web::get().to(page_handler::index))
            .route("/post/{slug}", web::get().to(page_handler::post_detail))
            .route("/search", web::get().to(page_handler::search_page))
            .route("/login", web::get().to(page_handler::login_page))
            .route("/register", web::get().to(page_handler::register_page))
    })
    .bind(&bind_addr)?
    .run()
    .await
}
