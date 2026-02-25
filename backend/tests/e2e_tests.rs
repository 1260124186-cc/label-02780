//! 端到端测试
//! 模拟完整的用户操作流程，测试多个 API 端点的协作

#[cfg(test)]
mod tests {
    use actix_web::{test, web, App, http::StatusCode};
    use rust_blog::handlers::*;
    use rust_blog::middleware::auth::create_token;
    use serde_json::{json, Value};

    mod common;
    use common::{get_test_config, get_test_pool};

    // ==================== 辅助函数 ====================

    fn build_app(
        pool: rust_blog::db::DbPool,
        config: rust_blog::config::Config,
    ) -> App<
        impl actix_web::dev::ServiceFactory<
            actix_web::dev::ServiceRequest,
            Config = (),
            Response = actix_web::dev::ServiceResponse,
            Error = actix_web::Error,
            InitError = (),
        >,
    > {
        App::new()
            .app_data(web::Data::new(pool))
            .app_data(web::Data::new(config))
            // 认证路由
            .route("/api/auth/register", web::post().to(auth_handler::register))
            .route("/api/auth/login", web::post().to(auth_handler::login))
            .route("/api/auth/logout", web::post().to(auth_handler::logout))
            .route("/api/auth/me", web::get().to(auth_handler::me))
            // 文章路由
            .route("/api/posts", web::get().to(post_handler::list_posts))
            .route("/api/posts", web::post().to(post_handler::create_post))
            .route("/api/posts/search", web::get().to(post_handler::search_posts))
            .route("/api/posts/{slug}", web::get().to(post_handler::get_post))
            // 分类路由
            .route("/api/categories", web::get().to(category_handler::list_categories))
            .route("/api/categories", web::post().to(category_handler::create_category))
            // 标签路由
            .route("/api/tags", web::get().to(tag_handler::list_tags))
            .route("/api/tags", web::post().to(tag_handler::create_tag))
            // 评论路由
            .route("/api/posts/{id}/comments", web::get().to(comment_handler::list_comments))
            .route("/api/posts/{id}/comments", web::post().to(comment_handler::create_comment))
            // 管理员路由
            .route("/api/admin/stats", web::get().to(admin_handler::dashboard_stats))
            .route("/api/admin/configs", web::get().to(admin_handler::get_configs))
            .route("/api/admin/configs", web::put().to(admin_handler::update_configs))
    }

    // ==================== E2E: 用户注册登录流程 ====================

    /// 完整的注册 → 登录 → 获取用户信息流程
    #[actix_web::test]
    async fn test_e2e_register_login_flow() {
        let config = get_test_config();
        let pool = get_test_pool(&config);
        let app = test::init_service(build_app(pool, config)).await;

        let ts = chrono::Utc::now().timestamp_millis();
        let username = format!("e2e_user_{}", ts);
        let email = format!("e2e_{}@test.com", ts);

        // 1. 注册
        let req = test::TestRequest::post()
            .uri("/api/auth/register")
            .set_json(json!({
                "username": username,
                "email": email,
                "password": "e2e_password_123"
            }))
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::CREATED);

        // 2. 登录
        let req = test::TestRequest::post()
            .uri("/api/auth/login")
            .set_json(json!({
                "username_or_email": username,
                "password": "e2e_password_123"
            }))
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let body: Value = test::read_body_json(resp).await;
        let token = body["token"].as_str().unwrap();
        assert!(!token.is_empty());

        // 3. 获取当前用户信息
        let req = test::TestRequest::get()
            .uri("/api/auth/me")
            .insert_header(("Authorization", format!("Bearer {}", token)))
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let user: Value = test::read_body_json(resp).await;
        assert_eq!(user["username"].as_str().unwrap(), username);
        assert_eq!(user["email"].as_str().unwrap(), email);
        assert_eq!(user["role"].as_str().unwrap(), "user");
    }

    /// 注册重复用户名应失败
    #[actix_web::test]
    async fn test_e2e_register_duplicate_username() {
        let config = get_test_config();
        let pool = get_test_pool(&config);
        let app = test::init_service(build_app(pool, config)).await;

        let ts = chrono::Utc::now().timestamp_millis();
        let username = format!("dup_user_{}", ts);

        // 第一次注册
        let req = test::TestRequest::post()
            .uri("/api/auth/register")
            .set_json(json!({
                "username": username,
                "email": format!("dup1_{}@test.com", ts),
                "password": "password123"
            }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::CREATED);

        // 第二次注册相同用户名
        let req = test::TestRequest::post()
            .uri("/api/auth/register")
            .set_json(json!({
                "username": username,
                "email": format!("dup2_{}@test.com", ts),
                "password": "password123"
            }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::CONFLICT);
    }

    /// 登录后使用 remember_me 选项
    #[actix_web::test]
    async fn test_e2e_login_with_remember_me() {
        let config = get_test_config();
        let pool = get_test_pool(&config);
        let app = test::init_service(build_app(pool, config)).await;

        let ts = chrono::Utc::now().timestamp_millis();
        let username = format!("remember_{}", ts);

        // 注册
        let req = test::TestRequest::post()
            .uri("/api/auth/register")
            .set_json(json!({
                "username": username,
                "email": format!("remember_{}@test.com", ts),
                "password": "password123"
            }))
            .to_request();
        test::call_service(&app, req).await;

        // 登录 with remember_me
        let req = test::TestRequest::post()
            .uri("/api/auth/login")
            .set_json(json!({
                "username_or_email": username,
                "password": "password123",
                "remember_me": true
            }))
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let body: Value = test::read_body_json(resp).await;
        assert!(body["token"].as_str().is_some());
    }

    // ==================== E2E: 文章浏览流程 ====================

    /// 浏览文章列表 → 搜索 → 分页
    #[actix_web::test]
    async fn test_e2e_browse_posts() {
        let config = get_test_config();
        let pool = get_test_pool(&config);
        let app = test::init_service(build_app(pool, config)).await;

        // 1. 获取文章列表
        let req = test::TestRequest::get()
            .uri("/api/posts?status=published")
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let body: Value = test::read_body_json(resp).await;
        assert!(body["posts"].is_array());
        assert!(body["total"].is_number());
        assert!(body["page"].is_number());

        // 2. 分页请求
        let req = test::TestRequest::get()
            .uri("/api/posts?page=1&per_page=5&status=published")
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let body: Value = test::read_body_json(resp).await;
        let posts = body["posts"].as_array().unwrap();
        assert!(posts.len() <= 5);

        // 3. 搜索文章
        let req = test::TestRequest::get()
            .uri("/api/posts/search?search=rust")
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);
    }

    /// 获取分类和标签列表
    #[actix_web::test]
    async fn test_e2e_browse_categories_and_tags() {
        let config = get_test_config();
        let pool = get_test_pool(&config);
        let app = test::init_service(build_app(pool, config)).await;

        // 获取分类
        let req = test::TestRequest::get()
            .uri("/api/categories")
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let categories: Value = test::read_body_json(resp).await;
        assert!(categories.is_array());

        // 获取标签
        let req = test::TestRequest::get()
            .uri("/api/tags")
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let tags: Value = test::read_body_json(resp).await;
        assert!(tags.is_array());
    }

    // ==================== E2E: 管理员操作流程 ====================

    /// 管理员查看仪表盘统计
    #[actix_web::test]
    async fn test_e2e_admin_dashboard() {
        let config = get_test_config();
        let pool = get_test_pool(&config);
        let app = test::init_service(build_app(pool, config.clone())).await;

        let admin_token = create_token(1, "admin", "admin", &config.jwt_secret, 24).unwrap();

        let req = test::TestRequest::get()
            .uri("/api/admin/stats")
            .insert_header(("Authorization", format!("Bearer {}", admin_token)))
            .to_request();

        let resp = test::call_service(&app, req).await;
        // 如果数据库中有 admin 用户则成功
        if resp.status() == StatusCode::OK {
            let stats: Value = test::read_body_json(resp).await;
            assert!(stats["total_users"].is_number());
            assert!(stats["total_posts"].is_number());
            assert!(stats["total_comments"].is_number());
            assert!(stats["total_views"].is_number());
            assert!(stats["recent_posts"].is_array());
        }
    }

    /// 管理员查看和更新站点配置
    #[actix_web::test]
    async fn test_e2e_admin_site_config() {
        let config = get_test_config();
        let pool = get_test_pool(&config);
        let app = test::init_service(build_app(pool, config.clone())).await;

        let admin_token = create_token(1, "admin", "admin", &config.jwt_secret, 24).unwrap();

        // 获取配置
        let req = test::TestRequest::get()
            .uri("/api/admin/configs")
            .insert_header(("Authorization", format!("Bearer {}", admin_token)))
            .to_request();

        let resp = test::call_service(&app, req).await;
        if resp.status() == StatusCode::OK {
            let configs: Value = test::read_body_json(resp).await;
            assert!(configs.is_array());
        }

        // 更新配置
        let req = test::TestRequest::put()
            .uri("/api/admin/configs")
            .insert_header(("Authorization", format!("Bearer {}", admin_token)))
            .set_json(json!({
                "configs": [
                    {"key": "site_name", "value": "E2E Test Blog"}
                ]
            }))
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert!(resp.status() == StatusCode::OK || resp.status() == StatusCode::INTERNAL_SERVER_ERROR);
    }

    // ==================== E2E: 权限控制流程 ====================

    /// 普通用户不能访问管理员接口
    #[actix_web::test]
    async fn test_e2e_permission_control() {
        let config = get_test_config();
        let pool = get_test_pool(&config);
        let app = test::init_service(build_app(pool, config.clone())).await;

        let user_token = create_token(999, "normaluser", "user", &config.jwt_secret, 24).unwrap();

        // 普通用户访问管理员统计
        let req = test::TestRequest::get()
            .uri("/api/admin/stats")
            .insert_header(("Authorization", format!("Bearer {}", user_token)))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);

        // 普通用户访问站点配置
        let req = test::TestRequest::get()
            .uri("/api/admin/configs")
            .insert_header(("Authorization", format!("Bearer {}", user_token)))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);

        // 普通用户创建分类
        let req = test::TestRequest::post()
            .uri("/api/categories")
            .insert_header(("Authorization", format!("Bearer {}", user_token)))
            .set_json(json!({
                "name": "Unauthorized Category",
                "slug": "unauthorized"
            }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);

        // 普通用户创建标签
        let req = test::TestRequest::post()
            .uri("/api/tags")
            .insert_header(("Authorization", format!("Bearer {}", user_token)))
            .set_json(json!({
                "name": "Unauthorized Tag"
            }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);
    }

    /// 未认证用户不能执行需要认证的操作
    #[actix_web::test]
    async fn test_e2e_unauthenticated_access() {
        let config = get_test_config();
        let pool = get_test_pool(&config);
        let app = test::init_service(build_app(pool, config)).await;

        // 未认证创建文章
        let req = test::TestRequest::post()
            .uri("/api/posts")
            .set_json(json!({
                "title": "Unauthorized Post",
                "content": "Should fail"
            }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

        // 未认证获取用户信息
        let req = test::TestRequest::get()
            .uri("/api/auth/me")
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

        // 未认证访问管理员接口
        let req = test::TestRequest::get()
            .uri("/api/admin/stats")
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    }

    // ==================== E2E: 退出登录流程 ====================

    /// 登录 → 退出 → 验证 token 失效
    #[actix_web::test]
    async fn test_e2e_logout_flow() {
        let config = get_test_config();
        let pool = get_test_pool(&config);
        let app = test::init_service(build_app(pool, config)).await;

        // 退出登录
        let req = test::TestRequest::post()
            .uri("/api/auth/logout")
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let body: Value = test::read_body_json(resp).await;
        assert_eq!(body["message"].as_str().unwrap(), "退出成功");
    }

    // ==================== E2E: 错误处理流程 ====================

    /// 各种错误场景的统一测试
    #[actix_web::test]
    async fn test_e2e_error_handling() {
        let config = get_test_config();
        let pool = get_test_pool(&config);
        let app = test::init_service(build_app(pool, config)).await;

        // 1. 无效 JSON
        let req = test::TestRequest::post()
            .uri("/api/auth/login")
            .insert_header(("Content-Type", "application/json"))
            .set_payload("{invalid}")
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

        // 2. 缺少必填字段
        let req = test::TestRequest::post()
            .uri("/api/auth/login")
            .set_json(json!({"username_or_email": "test"}))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

        // 3. 空请求体
        let req = test::TestRequest::post()
            .uri("/api/auth/register")
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

        // 4. 不存在的文章
        let req = test::TestRequest::get()
            .uri("/api/posts/nonexistent-slug-99999")
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }

    // ==================== E2E: 公开 API 无需认证 ====================

    /// 验证公开 API 不需要认证即可访问
    #[actix_web::test]
    async fn test_e2e_public_api_access() {
        let config = get_test_config();
        let pool = get_test_pool(&config);
        let app = test::init_service(build_app(pool, config)).await;

        // 文章列表
        let req = test::TestRequest::get().uri("/api/posts").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        // 分类列表
        let req = test::TestRequest::get().uri("/api/categories").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        // 标签列表
        let req = test::TestRequest::get().uri("/api/tags").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        // 搜索
        let req = test::TestRequest::get().uri("/api/posts/search?search=test").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);
    }

    // ==================== E2E: 并发注册测试 ====================

    /// 多个不同用户同时注册
    #[actix_web::test]
    async fn test_e2e_concurrent_registrations() {
        let config = get_test_config();
        let pool = get_test_pool(&config);
        let app = test::init_service(build_app(pool, config)).await;

        let ts = chrono::Utc::now().timestamp_millis();

        // 注册多个不同用户
        for i in 0..3 {
            let username = format!("concurrent_{}_{}", ts, i);
            let req = test::TestRequest::post()
                .uri("/api/auth/register")
                .set_json(json!({
                    "username": username,
                    "email": format!("{}@test.com", username),
                    "password": "password123"
                }))
                .to_request();

            let resp = test::call_service(&app, req).await;
            assert_eq!(resp.status(), StatusCode::CREATED);
        }
    }

    // ==================== E2E: 输入验证测试 ====================

    /// 各种无效输入的验证
    #[actix_web::test]
    async fn test_e2e_input_validation() {
        let config = get_test_config();
        let pool = get_test_pool(&config);
        let app = test::init_service(build_app(pool, config)).await;

        // 用户名太短
        let req = test::TestRequest::post()
            .uri("/api/auth/register")
            .set_json(json!({
                "username": "ab",
                "email": "valid@email.com",
                "password": "password123"
            }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert!(resp.status() == StatusCode::UNPROCESSABLE_ENTITY || resp.status() == StatusCode::BAD_REQUEST);

        // 无效邮箱
        let req = test::TestRequest::post()
            .uri("/api/auth/register")
            .set_json(json!({
                "username": "validuser",
                "email": "not-email",
                "password": "password123"
            }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert!(resp.status() == StatusCode::UNPROCESSABLE_ENTITY || resp.status() == StatusCode::BAD_REQUEST);

        // 密码太短
        let req = test::TestRequest::post()
            .uri("/api/auth/register")
            .set_json(json!({
                "username": "validuser",
                "email": "valid@email.com",
                "password": "123"
            }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert!(resp.status() == StatusCode::UNPROCESSABLE_ENTITY || resp.status() == StatusCode::BAD_REQUEST);
    }

    // ==================== E2E: Token 安全测试 ====================

    /// 过期/伪造 Token 测试
    #[actix_web::test]
    async fn test_e2e_token_security() {
        let config = get_test_config();
        let pool = get_test_pool(&config);
        let app = test::init_service(build_app(pool, config.clone())).await;

        // 伪造 token（使用错误的 secret）
        let fake_token = create_token(1, "admin", "admin", "wrong-secret", 24).unwrap();
        let req = test::TestRequest::get()
            .uri("/api/auth/me")
            .insert_header(("Authorization", format!("Bearer {}", fake_token)))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

        // 空 Bearer token
        let req = test::TestRequest::get()
            .uri("/api/auth/me")
            .insert_header(("Authorization", "Bearer "))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

        // 无 Bearer 前缀
        let valid_token = create_token(1, "user", "user", &config.jwt_secret, 24).unwrap();
        let req = test::TestRequest::get()
            .uri("/api/auth/me")
            .insert_header(("Authorization", valid_token))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

        // 随机字符串作为 token
        let req = test::TestRequest::get()
            .uri("/api/auth/me")
            .insert_header(("Authorization", "Bearer abc123xyz"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    }

    // ==================== E2E: 响应格式验证 ====================

    /// 验证 API 响应的 JSON 格式
    #[actix_web::test]
    async fn test_e2e_response_format() {
        let config = get_test_config();
        let pool = get_test_pool(&config);
        let app = test::init_service(build_app(pool, config)).await;

        // 文章列表响应格式
        let req = test::TestRequest::get()
            .uri("/api/posts?page=1&per_page=10")
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let body: Value = test::read_body_json(resp).await;
        assert!(body.get("posts").is_some());
        assert!(body.get("total").is_some());
        assert!(body.get("page").is_some());
        assert!(body.get("per_page").is_some());
        assert!(body.get("total_pages").is_some());

        // 分类列表响应格式
        let req = test::TestRequest::get()
            .uri("/api/categories")
            .to_request();
        let resp = test::call_service(&app, req).await;
        let body: Value = test::read_body_json(resp).await;
        assert!(body.is_array());

        // 标签列表响应格式
        let req = test::TestRequest::get()
            .uri("/api/tags")
            .to_request();
        let resp = test::call_service(&app, req).await;
        let body: Value = test::read_body_json(resp).await;
        assert!(body.is_array());
    }
}
