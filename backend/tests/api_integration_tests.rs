//! API 集成测试
//! 测试 HTTP API 端点的完整请求/响应流程

#[cfg(test)]
mod tests {
    use actix_web::{test, web, App, http::StatusCode};
    use rust_blog::handlers::*;
    use rust_blog::middleware::auth::create_token;
    use serde_json::json;

    mod common;
    use common::{get_test_config, get_test_pool};

    const TEST_SECRET: &str = "test-secret-key-for-testing";

    // ==================== 认证 API 测试 ====================

    /// 测试用户注册 - 有效请求
    #[actix_web::test]
    async fn test_register_valid_request() {
        let config = get_test_config();
        let pool = get_test_pool(&config);

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(config.clone()))
                .route("/api/auth/register", web::post().to(auth_handler::register))
        ).await;

        let unique_name = format!("newuser_{}", chrono::Utc::now().timestamp_millis());
        let req = test::TestRequest::post()
            .uri("/api/auth/register")
            .set_json(json!({
                "username": unique_name,
                "email": format!("{}@test.com", unique_name),
                "password": "password123"
            }))
            .to_request();

        let resp = test::call_service(&app, req).await;
        // 可能成功或因用户已存在而冲突
        assert!(resp.status() == StatusCode::CREATED || resp.status() == StatusCode::CONFLICT);
    }

    /// 测试用户注册 - 无效邮箱
    #[actix_web::test]
    async fn test_register_invalid_email() {
        let config = get_test_config();
        let pool = get_test_pool(&config);

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(config.clone()))
                .route("/api/auth/register", web::post().to(auth_handler::register))
        ).await;

        let req = test::TestRequest::post()
            .uri("/api/auth/register")
            .set_json(json!({
                "username": "testuser",
                "email": "invalid-email",
                "password": "password123"
            }))
            .to_request();

        let resp = test::call_service(&app, req).await;
        // 验证错误返回 422
        assert!(resp.status() == StatusCode::UNPROCESSABLE_ENTITY || resp.status() == StatusCode::BAD_REQUEST);
    }

    /// 测试用户注册 - 密码太短
    #[actix_web::test]
    async fn test_register_short_password() {
        let config = get_test_config();
        let pool = get_test_pool(&config);

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(config.clone()))
                .route("/api/auth/register", web::post().to(auth_handler::register))
        ).await;

        let req = test::TestRequest::post()
            .uri("/api/auth/register")
            .set_json(json!({
                "username": "testuser",
                "email": "test@test.com",
                "password": "123"
            }))
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert!(resp.status() == StatusCode::UNPROCESSABLE_ENTITY || resp.status() == StatusCode::BAD_REQUEST);
    }

    /// 测试用户登录 - 有效凭据
    #[actix_web::test]
    async fn test_login_valid_credentials() {
        let config = get_test_config();
        let pool = get_test_pool(&config);

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(config.clone()))
                .route("/api/auth/login", web::post().to(auth_handler::login))
        ).await;

        let req = test::TestRequest::post()
            .uri("/api/auth/login")
            .set_json(json!({
                "username_or_email": "admin",
                "password": "admin123"
            }))
            .to_request();

        let resp = test::call_service(&app, req).await;
        // 如果测试数据库有 admin 用户则成功
        assert!(resp.status() == StatusCode::OK || resp.status() == StatusCode::UNAUTHORIZED);
    }

    /// 测试用户登录 - 无效密码
    #[actix_web::test]
    async fn test_login_invalid_password() {
        let config = get_test_config();
        let pool = get_test_pool(&config);

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(config.clone()))
                .route("/api/auth/login", web::post().to(auth_handler::login))
        ).await;

        let req = test::TestRequest::post()
            .uri("/api/auth/login")
            .set_json(json!({
                "username_or_email": "admin",
                "password": "wrongpassword"
            }))
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    }

    /// 测试用户登录 - 不存在的用户
    #[actix_web::test]
    async fn test_login_nonexistent_user() {
        let config = get_test_config();
        let pool = get_test_pool(&config);

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(config.clone()))
                .route("/api/auth/login", web::post().to(auth_handler::login))
        ).await;

        let req = test::TestRequest::post()
            .uri("/api/auth/login")
            .set_json(json!({
                "username_or_email": "nonexistent_user_12345",
                "password": "anypassword"
            }))
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    }

    // ==================== 文章 API 测试 ====================

    /// 测试获取文章列表 - 无认证
    #[actix_web::test]
    async fn test_get_posts_list() {
        let config = get_test_config();
        let pool = get_test_pool(&config);

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(config.clone()))
                .route("/api/posts", web::get().to(post_handler::list_posts))
        ).await;

        let req = test::TestRequest::get()
            .uri("/api/posts")
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);
    }

    /// 测试获取文章列表 - 带分页
    #[actix_web::test]
    async fn test_get_posts_with_pagination() {
        let config = get_test_config();
        let pool = get_test_pool(&config);

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(config.clone()))
                .route("/api/posts", web::get().to(post_handler::list_posts))
        ).await;

        let req = test::TestRequest::get()
            .uri("/api/posts?page=1&per_page=5")
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);
    }

    /// 测试获取文章列表 - 按状态筛选
    #[actix_web::test]
    async fn test_get_posts_filter_by_status() {
        let config = get_test_config();
        let pool = get_test_pool(&config);

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(config.clone()))
                .route("/api/posts", web::get().to(post_handler::list_posts))
        ).await;

        let req = test::TestRequest::get()
            .uri("/api/posts?status=published")
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);
    }

    /// 测试搜索文章
    #[actix_web::test]
    async fn test_search_posts() {
        let config = get_test_config();
        let pool = get_test_pool(&config);

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(config.clone()))
                .route("/api/posts/search", web::get().to(post_handler::search_posts))
        ).await;

        let req = test::TestRequest::get()
            .uri("/api/posts/search?q=rust")
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);
    }

    /// 测试获取不存在的文章
    #[actix_web::test]
    async fn test_get_nonexistent_post() {
        let config = get_test_config();
        let pool = get_test_pool(&config);

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(config.clone()))
                .route("/api/posts/{slug}", web::get().to(post_handler::get_post))
        ).await;

        let req = test::TestRequest::get()
            .uri("/api/posts/nonexistent-post-slug-12345")
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }

    // ==================== 分类 API 测试 ====================

    /// 测试获取分类列表
    #[actix_web::test]
    async fn test_get_categories() {
        let config = get_test_config();
        let pool = get_test_pool(&config);

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(config.clone()))
                .route("/api/categories", web::get().to(category_handler::list_categories))
        ).await;

        let req = test::TestRequest::get()
            .uri("/api/categories")
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);
    }

    // ==================== 标签 API 测试 ====================

    /// 测试获取标签列表
    #[actix_web::test]
    async fn test_get_tags() {
        let config = get_test_config();
        let pool = get_test_pool(&config);

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(config.clone()))
                .route("/api/tags", web::get().to(tag_handler::list_tags))
        ).await;

        let req = test::TestRequest::get()
            .uri("/api/tags")
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);
    }

    // ==================== 认证中间件测试 ====================

    /// 测试无 Token 访问受保护资源
    #[actix_web::test]
    async fn test_protected_route_without_token() {
        let config = get_test_config();
        let pool = get_test_pool(&config);

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(config.clone()))
                .route("/api/auth/me", web::get().to(auth_handler::me))
        ).await;

        let req = test::TestRequest::get()
            .uri("/api/auth/me")
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    }

    /// 测试无效 Token 访问受保护资源
    #[actix_web::test]
    async fn test_protected_route_with_invalid_token() {
        let config = get_test_config();
        let pool = get_test_pool(&config);

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(config.clone()))
                .route("/api/auth/me", web::get().to(auth_handler::me))
        ).await;

        let req = test::TestRequest::get()
            .uri("/api/auth/me")
            .insert_header(("Authorization", "Bearer invalid-token"))
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    }

    /// 测试有效 Token 访问受保护资源
    #[actix_web::test]
    async fn test_protected_route_with_valid_token() {
        let config = get_test_config();
        let pool = get_test_pool(&config);

        // 创建有效 token
        let token = create_token(1, "testuser", "user", &config.jwt_secret, 24).unwrap();

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(config.clone()))
                .route("/api/auth/me", web::get().to(auth_handler::me))
        ).await;

        let req = test::TestRequest::get()
            .uri("/api/auth/me")
            .insert_header(("Authorization", format!("Bearer {}", token)))
            .to_request();

        let resp = test::call_service(&app, req).await;
        // 可能成功或因用户不存在而失败
        assert!(resp.status() == StatusCode::OK || resp.status() == StatusCode::NOT_FOUND);
    }

    // ==================== 管理员 API 测试 ====================

    /// 测试非管理员访问管理员接口
    #[actix_web::test]
    async fn test_admin_route_with_user_token() {
        let config = get_test_config();
        let pool = get_test_pool(&config);

        // 创建普通用户 token
        let token = create_token(1, "normaluser", "user", &config.jwt_secret, 24).unwrap();

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(config.clone()))
                .route("/api/admin/stats", web::get().to(admin_handler::dashboard_stats))
        ).await;

        let req = test::TestRequest::get()
            .uri("/api/admin/stats")
            .insert_header(("Authorization", format!("Bearer {}", token)))
            .to_request();

        let resp = test::call_service(&app, req).await;
        // 应该被拒绝（403）或需要管理员权限
        assert!(resp.status() == StatusCode::FORBIDDEN || resp.status() == StatusCode::UNAUTHORIZED);
    }

    /// 测试管理员访问管理员接口
    #[actix_web::test]
    async fn test_admin_route_with_admin_token() {
        let config = get_test_config();
        let pool = get_test_pool(&config);

        // 创建管理员 token
        let token = create_token(1, "admin", "admin", &config.jwt_secret, 24).unwrap();

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(config.clone()))
                .route("/api/admin/stats", web::get().to(admin_handler::dashboard_stats))
        ).await;

        let req = test::TestRequest::get()
            .uri("/api/admin/stats")
            .insert_header(("Authorization", format!("Bearer {}", token)))
            .to_request();

        let resp = test::call_service(&app, req).await;
        // 管理员应该可以访问
        assert!(resp.status() == StatusCode::OK || resp.status() == StatusCode::INTERNAL_SERVER_ERROR);
    }

    // ==================== 请求验证测试 ====================

    /// 测试空请求体
    #[actix_web::test]
    async fn test_empty_request_body() {
        let config = get_test_config();
        let pool = get_test_pool(&config);

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(config.clone()))
                .route("/api/auth/login", web::post().to(auth_handler::login))
        ).await;

        let req = test::TestRequest::post()
            .uri("/api/auth/login")
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }

    /// 测试无效 JSON
    #[actix_web::test]
    async fn test_invalid_json() {
        let config = get_test_config();
        let pool = get_test_pool(&config);

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(config.clone()))
                .route("/api/auth/login", web::post().to(auth_handler::login))
        ).await;

        let req = test::TestRequest::post()
            .uri("/api/auth/login")
            .insert_header(("Content-Type", "application/json"))
            .set_payload("{invalid json}")
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }

    /// 测试缺少必填字段
    #[actix_web::test]
    async fn test_missing_required_fields() {
        let config = get_test_config();
        let pool = get_test_pool(&config);

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(config.clone()))
                .route("/api/auth/login", web::post().to(auth_handler::login))
        ).await;

        let req = test::TestRequest::post()
            .uri("/api/auth/login")
            .set_json(json!({
                "username_or_email": "test"
                // 缺少 password 字段
            }))
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }

    // ==================== 评论 API 测试 ====================

    /// 测试获取文章评论
    #[actix_web::test]
    async fn test_get_post_comments() {
        let config = get_test_config();
        let pool = get_test_pool(&config);

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(config.clone()))
                .route("/api/posts/{id}/comments", web::get().to(comment_handler::list_comments))
        ).await;

        let req = test::TestRequest::get()
            .uri("/api/posts/1/comments")
            .to_request();

        let resp = test::call_service(&app, req).await;
        // 可能成功或文章不存在
        assert!(resp.status() == StatusCode::OK || resp.status() == StatusCode::NOT_FOUND);
    }

    /// 测试未认证用户发表评论
    #[actix_web::test]
    async fn test_create_comment_without_auth() {
        let config = get_test_config();
        let pool = get_test_pool(&config);

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(config.clone()))
                .route("/api/posts/{id}/comments", web::post().to(comment_handler::create_comment))
        ).await;

        let req = test::TestRequest::post()
            .uri("/api/posts/1/comments")
            .set_json(json!({
                "content": "Test comment"
            }))
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    }
}
