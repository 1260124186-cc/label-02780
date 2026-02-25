#[cfg(test)]
mod tests {
    use rust_blog::models::comment::{CreateCommentRequest, CommentResponse};
    use rust_blog::models::user::UserResponse;
    use rust_blog::errors::AppError;

    // ==================== 评论创建请求测试 ====================

    #[test]
    fn test_create_comment_request() {
        let json = r#"{"content":"Great post!","parent_id":null}"#;
        let req: CreateCommentRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.content, "Great post!");
        assert!(req.parent_id.is_none());
    }

    #[test]
    fn test_create_comment_with_parent() {
        let json = r#"{"content":"Reply","parent_id":1}"#;
        let req: CreateCommentRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.parent_id, Some(1));
    }

    #[test]
    fn test_create_comment_without_parent_field() {
        let json = r#"{"content":"No parent field"}"#;
        let req: CreateCommentRequest = serde_json::from_str(json).unwrap();
        assert!(req.parent_id.is_none());
    }

    #[test]
    fn test_create_comment_empty_content() {
        let json = r#"{"content":""}"#;
        let req: CreateCommentRequest = serde_json::from_str(json).unwrap();
        assert!(req.content.is_empty());
    }

    #[test]
    fn test_create_comment_long_content() {
        let long_content = "A".repeat(5000);
        let json = format!(r#"{{"content":"{}"}}"#, long_content);
        let req: CreateCommentRequest = serde_json::from_str(&json).unwrap();
        assert_eq!(req.content.len(), 5000);
    }

    #[test]
    fn test_create_comment_unicode_content() {
        let json = r#"{"content":"这是一条中文评论 🎉"}"#;
        let req: CreateCommentRequest = serde_json::from_str(json).unwrap();
        assert!(req.content.contains("中文"));
        assert!(req.content.contains("🎉"));
    }

    #[test]
    fn test_create_comment_with_html() {
        let json = r#"{"content":"<script>alert('xss')</script>"}"#;
        let req: CreateCommentRequest = serde_json::from_str(json).unwrap();
        // 内容应该被清理（在服务层）
        assert!(req.content.contains("<script>"));
    }

    #[test]
    fn test_create_comment_nested_reply() {
        let json = r#"{"content":"Nested reply","parent_id":999}"#;
        let req: CreateCommentRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.parent_id, Some(999));
    }

    // ==================== 评论响应测试 ====================

    #[test]
    fn test_comment_response_serialization() {
        let response = CommentResponse {
            id: 1,
            content: "Test comment".to_string(),
            user: UserResponse {
                id: 1,
                username: "testuser".to_string(),
                email: "test@test.com".to_string(),
                role: "user".to_string(),
                avatar: None,
                bio: None,
                is_active: true,
                created_at: chrono::Utc::now().naive_utc(),
            },
            parent_id: None,
            status: "pending".to_string(),
            created_at: chrono::Utc::now().naive_utc(),
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("\"id\":1"));
        assert!(json.contains("Test comment"));
        assert!(json.contains("testuser"));
        assert!(json.contains("\"status\":\"pending\""));
    }

    #[test]
    fn test_comment_response_with_parent() {
        let response = CommentResponse {
            id: 2,
            content: "Reply comment".to_string(),
            user: UserResponse {
                id: 2,
                username: "replier".to_string(),
                email: "reply@test.com".to_string(),
                role: "user".to_string(),
                avatar: None,
                bio: None,
                is_active: true,
                created_at: chrono::Utc::now().naive_utc(),
            },
            parent_id: Some(1),
            status: "approved".to_string(),
            created_at: chrono::Utc::now().naive_utc(),
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("\"parent_id\":1"));
        assert!(json.contains("\"status\":\"approved\""));
    }

    #[test]
    fn test_comment_status_values() {
        let statuses = vec!["pending", "approved", "rejected"];
        for status in statuses {
            let response = CommentResponse {
                id: 1,
                content: "Test".to_string(),
                user: UserResponse {
                    id: 1,
                    username: "user".to_string(),
                    email: "user@test.com".to_string(),
                    role: "user".to_string(),
                    avatar: None,
                    bio: None,
                    is_active: true,
                    created_at: chrono::Utc::now().naive_utc(),
                },
                parent_id: None,
                status: status.to_string(),
                created_at: chrono::Utc::now().naive_utc(),
            };
            assert_eq!(response.status, status);
        }
    }

    // ==================== AppError 测试 ====================

    #[test]
    fn test_app_error_display() {
        let err = AppError::not_found("Post not found");
        let display = format!("{}", err);
        assert!(display.contains("POST_3001"));
        assert!(display.contains("Post not found"));

        let err = AppError::token_invalid();
        let display = format!("{}", err);
        assert!(display.contains("AUTH_1002"));

        let err = AppError::admin_required();
        let display = format!("{}", err);
        assert!(display.contains("AUTH_1007"));
    }

    #[test]
    fn test_app_error_response() {
        use actix_web::ResponseError;

        let err = AppError::not_found("Not found");
        let response = err.error_response();
        assert_eq!(response.status(), actix_web::http::StatusCode::NOT_FOUND);

        let err = AppError::token_invalid();
        let response = err.error_response();
        assert_eq!(response.status(), actix_web::http::StatusCode::UNAUTHORIZED);

        let err = AppError::bad_request("Bad request");
        let response = err.error_response();
        assert_eq!(response.status(), actix_web::http::StatusCode::BAD_REQUEST);
    }

    #[test]
    fn test_app_error_forbidden() {
        use actix_web::ResponseError;

        let err = AppError::permission_denied("Access denied");
        let response = err.error_response();
        assert_eq!(response.status(), actix_web::http::StatusCode::FORBIDDEN);
    }

    #[test]
    fn test_app_error_conflict() {
        use actix_web::ResponseError;

        let err = AppError::user_already_exists("username");
        let response = err.error_response();
        assert_eq!(response.status(), actix_web::http::StatusCode::CONFLICT);
    }

    #[test]
    fn test_app_error_internal() {
        use actix_web::ResponseError;

        let err = AppError::internal("Database error");
        let response = err.error_response();
        assert_eq!(response.status(), actix_web::http::StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[test]
    fn test_app_error_validation() {
        use actix_web::ResponseError;

        let err = AppError::validation_error("Invalid input");
        let response = err.error_response();
        assert_eq!(response.status(), actix_web::http::StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[test]
    fn test_app_error_with_details() {
        use actix_web::ResponseError;

        let err = AppError::post_not_found("hello-world");
        assert_eq!(err.error_code, "POST_3001");
        assert!(err.details.as_ref().unwrap().contains("hello-world"));

        let err = AppError::user_not_found(42);
        assert_eq!(err.error_code, "USER_2001");
        assert!(err.details.as_ref().unwrap().contains("42"));

        let err = AppError::token_expired();
        assert_eq!(err.error_code, "AUTH_1003");
        let response = err.error_response();
        assert_eq!(response.status(), actix_web::http::StatusCode::UNAUTHORIZED);
    }

    #[test]
    fn test_app_error_error_codes() {
        use actix_web::ResponseError;

        // 验证不同错误类型返回正确的错误码
        let err = AppError::token_missing();
        assert_eq!(err.error_code, "AUTH_1001");
        assert_eq!(err.status_code(), actix_web::http::StatusCode::UNAUTHORIZED);

        let err = AppError::account_disabled();
        assert_eq!(err.error_code, "AUTH_1005");
        assert_eq!(err.status_code(), actix_web::http::StatusCode::FORBIDDEN);

        let err = AppError::db_error("connection timeout");
        assert_eq!(err.error_code, "DB_7002");
        assert_eq!(err.status_code(), actix_web::http::StatusCode::INTERNAL_SERVER_ERROR);
        assert!(err.details.as_ref().unwrap().contains("connection timeout"));

        let err = AppError::template_error("missing variable");
        assert_eq!(err.error_code, "INTERNAL_9002");
    }

    // ==================== 密码哈希测试 ====================

    #[test]
    fn test_bcrypt_password_hashing() {
        let password = "test_password_123";
        let hash = bcrypt::hash(password, 4).unwrap(); // Use low cost for tests
        assert!(bcrypt::verify(password, &hash).unwrap());
        assert!(!bcrypt::verify("wrong_password", &hash).unwrap());
    }

    #[test]
    fn test_bcrypt_special_characters() {
        let password = "p@$$w0rd!#$%^&*()";
        let hash = bcrypt::hash(password, 4).unwrap();
        assert!(bcrypt::verify(password, &hash).unwrap());
    }

    #[test]
    fn test_bcrypt_unicode_password() {
        let password = "密码测试123";
        let hash = bcrypt::hash(password, 4).unwrap();
        assert!(bcrypt::verify(password, &hash).unwrap());
    }

    // ==================== Slug 生成测试 ====================

    #[test]
    fn test_slug_generation() {
        let title = "Hello World Post";
        let slug = slug::slugify(title);
        assert_eq!(slug, "hello-world-post");
    }

    #[test]
    fn test_slug_special_chars() {
        let title = "Rust 编程 & Web 开发";
        let slug = slug::slugify(title);
        assert!(!slug.contains(' '));
        assert!(!slug.contains('&'));
    }

    #[test]
    fn test_slug_numbers() {
        let title = "Top 10 Tips";
        let slug = slug::slugify(title);
        assert!(slug.contains("10"));
    }

    #[test]
    fn test_slug_empty_string() {
        let title = "";
        let slug = slug::slugify(title);
        assert!(slug.is_empty());
    }

    #[test]
    fn test_slug_only_special_chars() {
        let title = "!@#$%^&*()";
        let slug = slug::slugify(title);
        // 应该返回空或只有有效字符
        assert!(!slug.contains('!'));
    }

    // ==================== XSS 防护测试 ====================

    #[test]
    fn test_ammonia_sanitize_script() {
        let dirty = "<script>alert('xss')</script>";
        let clean = ammonia::clean(dirty);
        assert!(!clean.contains("<script>"));
    }

    #[test]
    fn test_ammonia_sanitize_onclick() {
        let dirty = "<div onclick=\"alert('xss')\">Click me</div>";
        let clean = ammonia::clean(dirty);
        assert!(!clean.contains("onclick"));
    }

    #[test]
    fn test_ammonia_sanitize_img_onerror() {
        let dirty = "<img src=x onerror=alert('xss')>";
        let clean = ammonia::clean(dirty);
        assert!(!clean.contains("onerror"));
    }

    #[test]
    fn test_ammonia_preserves_safe_html() {
        let safe = "<p>Hello <strong>World</strong></p>";
        let clean = ammonia::clean(safe);
        assert!(clean.contains("<p>"));
        assert!(clean.contains("<strong>"));
    }

    #[test]
    fn test_ammonia_sanitize_javascript_url() {
        let dirty = "<a href=\"javascript:alert('xss')\">Click</a>";
        let clean = ammonia::clean(dirty);
        assert!(!clean.contains("javascript:"));
    }

    // ==================== 评论嵌套测试 ====================

    #[test]
    fn test_comment_thread_structure() {
        let comments = vec![
            CommentResponse {
                id: 1,
                content: "Root comment".to_string(),
                user: UserResponse {
                    id: 1,
                    username: "user1".to_string(),
                    email: "user1@test.com".to_string(),
                    role: "user".to_string(),
                    avatar: None,
                    bio: None,
                    is_active: true,
                    created_at: chrono::Utc::now().naive_utc(),
                },
                parent_id: None,
                status: "approved".to_string(),
                created_at: chrono::Utc::now().naive_utc(),
            },
            CommentResponse {
                id: 2,
                content: "Reply to root".to_string(),
                user: UserResponse {
                    id: 2,
                    username: "user2".to_string(),
                    email: "user2@test.com".to_string(),
                    role: "user".to_string(),
                    avatar: None,
                    bio: None,
                    is_active: true,
                    created_at: chrono::Utc::now().naive_utc(),
                },
                parent_id: Some(1),
                status: "approved".to_string(),
                created_at: chrono::Utc::now().naive_utc(),
            },
        ];

        // 验证评论结构
        assert!(comments[0].parent_id.is_none());
        assert_eq!(comments[1].parent_id, Some(1));
    }
}
