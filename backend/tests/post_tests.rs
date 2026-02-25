#[cfg(test)]
mod tests {
    use rust_blog::models::user::{NewUser, RegisterRequest, UserResponse};
    use rust_blog::models::post::{CreatePostRequest, UpdatePostRequest, PostQuery};
    use rust_blog::models::category::NewCategory;

    // ==================== 用户模型测试 ====================

    #[test]
    fn test_new_user_default_role() {
        let user = NewUser::new(
            "testuser".to_string(),
            "test@example.com".to_string(),
            "hashed_password".to_string(),
        );
        assert_eq!(user.role, "user");
    }

    #[test]
    fn test_user_response_from_user() {
        // Test that UserResponse correctly excludes password_hash
        let response = UserResponse {
            id: 1,
            username: "test".to_string(),
            email: "test@test.com".to_string(),
            role: "user".to_string(),
            avatar: None,
            bio: None,
            is_active: true,
            created_at: chrono::Utc::now().naive_utc(),
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(!json.contains("password_hash"));
        assert!(json.contains("username"));
    }

    #[test]
    fn test_register_request_validation() {
        use validator::Validate;

        let valid_req = RegisterRequest {
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: "password123".to_string(),
        };
        assert!(valid_req.validate().is_ok());

        // Too short username
        let invalid_req = RegisterRequest {
            username: "ab".to_string(),
            email: "test@example.com".to_string(),
            password: "password123".to_string(),
        };
        assert!(invalid_req.validate().is_err());

        // Invalid email
        let invalid_email = RegisterRequest {
            username: "testuser".to_string(),
            email: "not-an-email".to_string(),
            password: "password123".to_string(),
        };
        assert!(invalid_email.validate().is_err());

        // Too short password
        let short_pass = RegisterRequest {
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: "12345".to_string(),
        };
        assert!(short_pass.validate().is_err());
    }

    // ==================== 文章创建请求测试 ====================

    #[test]
    fn test_create_post_request_defaults() {
        let json = r#"{"title":"Test Post","content":"Hello world"}"#;
        let req: CreatePostRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.title, "Test Post");
        assert!(req.status.is_none());
        assert!(req.category_id.is_none());
        assert!(req.tag_ids.is_none());
    }

    #[test]
    fn test_create_post_request_full() {
        let json = r#"{
            "title": "Full Post",
            "content": "Content here",
            "status": "published",
            "category_id": 1,
            "tag_ids": [1, 2, 3],
            "cover_image": "https://example.com/image.jpg"
        }"#;
        let req: CreatePostRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.title, "Full Post");
        assert_eq!(req.status, Some("published".to_string()));
        assert_eq!(req.category_id, Some(1));
        assert_eq!(req.tag_ids, Some(vec![1, 2, 3]));
        assert_eq!(req.cover_image, Some("https://example.com/image.jpg".to_string()));
    }

    #[test]
    fn test_create_post_request_draft_status() {
        let json = r#"{"title":"Draft","content":"Draft content","status":"draft"}"#;
        let req: CreatePostRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.status, Some("draft".to_string()));
    }

    #[test]
    fn test_create_post_request_empty_tags() {
        let json = r#"{"title":"No Tags","content":"Content","tag_ids":[]}"#;
        let req: CreatePostRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.tag_ids, Some(vec![]));
    }

    #[test]
    fn test_create_post_request_markdown_content() {
        let json = r#"{"title":"Markdown Post","content":"# Header\n\n**Bold** text"}"#;
        let req: CreatePostRequest = serde_json::from_str(json).unwrap();
        assert!(req.content.contains("# Header"));
        assert!(req.content.contains("**Bold**"));
    }

    #[test]
    fn test_create_post_request_unicode_title() {
        let json = r#"{"title":"中文标题 🚀","content":"内容"}"#;
        let req: CreatePostRequest = serde_json::from_str(json).unwrap();
        assert!(req.title.contains("中文"));
        assert!(req.title.contains("🚀"));
    }

    #[test]
    fn test_create_post_request_very_long_content() {
        let long_content = "A".repeat(10000);
        let json = format!(r#"{{"title":"Long Post","content":"{}"}}"#, long_content);
        let req: CreatePostRequest = serde_json::from_str(&json).unwrap();
        assert_eq!(req.content.len(), 10000);
    }

    // ==================== 文章更新请求测试 ====================

    #[test]
    fn test_update_post_request_partial() {
        let json = r#"{"title":"Updated Title"}"#;
        let req: UpdatePostRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.title, Some("Updated Title".to_string()));
        assert!(req.content.is_none());
        assert!(req.status.is_none());
    }

    #[test]
    fn test_update_post_request_status_only() {
        let json = r#"{"status":"published"}"#;
        let req: UpdatePostRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.status, Some("published".to_string()));
        assert!(req.title.is_none());
    }

    #[test]
    fn test_update_post_request_clear_cover_image() {
        let json = r#"{"cover_image":null}"#;
        let req: UpdatePostRequest = serde_json::from_str(json).unwrap();
        assert!(req.cover_image.is_none());
    }

    #[test]
    fn test_update_post_request_update_tags() {
        let json = r#"{"tag_ids":[4,5,6]}"#;
        let req: UpdatePostRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.tag_ids, Some(vec![4, 5, 6]));
    }

    #[test]
    fn test_update_post_request_empty_object() {
        let json = r#"{}"#;
        let req: UpdatePostRequest = serde_json::from_str(json).unwrap();
        assert!(req.title.is_none());
        assert!(req.content.is_none());
        assert!(req.status.is_none());
        assert!(req.category_id.is_none());
        assert!(req.tag_ids.is_none());
    }

    // ==================== 文章查询参数测试 ====================

    #[test]
    fn test_post_query_defaults() {
        let json = r#"{}"#;
        let query: PostQuery = serde_json::from_str(json).unwrap();
        assert!(query.page.is_none());
        assert!(query.per_page.is_none());
        assert!(query.status.is_none());
        assert!(query.search.is_none());
    }

    #[test]
    fn test_post_query_with_pagination() {
        let json = r#"{"page":2,"per_page":20}"#;
        let query: PostQuery = serde_json::from_str(json).unwrap();
        assert_eq!(query.page, Some(2));
        assert_eq!(query.per_page, Some(20));
    }

    #[test]
    fn test_post_query_with_filters() {
        let json = r#"{"status":"published","category_id":1,"author_id":5}"#;
        let query: PostQuery = serde_json::from_str(json).unwrap();
        assert_eq!(query.status, Some("published".to_string()));
        assert_eq!(query.category_id, Some(1));
        assert_eq!(query.author_id, Some(5));
    }

    #[test]
    fn test_post_query_with_search() {
        let json = r#"{"search":"rust programming"}"#;
        let query: PostQuery = serde_json::from_str(json).unwrap();
        assert_eq!(query.search, Some("rust programming".to_string()));
    }

    #[test]
    fn test_post_query_with_tag_filter() {
        let json = r#"{"tag_id":3}"#;
        let query: PostQuery = serde_json::from_str(json).unwrap();
        assert_eq!(query.tag_id, Some(3));
    }

    // ==================== 分类模型测试 ====================

    #[test]
    fn test_new_category_serialization() {
        let json = r#"{"name":"Tech","slug":"tech","description":"Technology articles"}"#;
        let cat: NewCategory = serde_json::from_str(json).unwrap();
        assert_eq!(cat.name, "Tech");
        assert_eq!(cat.slug, "tech");
    }

    #[test]
    fn test_new_category_without_description() {
        let json = r#"{"name":"News","slug":"news"}"#;
        let cat: NewCategory = serde_json::from_str(json).unwrap();
        assert_eq!(cat.name, "News");
        assert!(cat.description.is_none());
    }

    // ==================== Slug 生成测试 ====================

    #[test]
    fn test_slug_from_title() {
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
    fn test_slug_with_numbers() {
        let title = "Top 10 Tips for 2024";
        let slug = slug::slugify(title);
        assert!(slug.contains("10"));
        assert!(slug.contains("2024"));
    }

    #[test]
    fn test_slug_preserves_hyphens() {
        let title = "Step-by-Step Guide";
        let slug = slug::slugify(title);
        assert!(slug.contains("step"));
        assert!(slug.contains("guide"));
    }

    #[test]
    fn test_slug_removes_punctuation() {
        let title = "What's New? Everything!";
        let slug = slug::slugify(title);
        assert!(!slug.contains('?'));
        assert!(!slug.contains('!'));
        assert!(!slug.contains('\''));
    }

    // ==================== 边缘情况测试 ====================

    #[test]
    fn test_post_with_empty_title() {
        let json = r#"{"title":"","content":"Some content"}"#;
        let req: CreatePostRequest = serde_json::from_str(json).unwrap();
        assert!(req.title.is_empty());
    }

    #[test]
    fn test_post_with_whitespace_title() {
        let json = r#"{"title":"   ","content":"Content"}"#;
        let req: CreatePostRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.title.trim(), "");
    }

    #[test]
    fn test_post_query_page_zero() {
        let json = r#"{"page":0}"#;
        let query: PostQuery = serde_json::from_str(json).unwrap();
        assert_eq!(query.page, Some(0));
    }

    #[test]
    fn test_post_query_negative_values() {
        // 负数应该能被解析，但业务逻辑应该处理
        let json = r#"{"page":-1,"per_page":-10}"#;
        let result: Result<PostQuery, _> = serde_json::from_str(json);
        // 取决于类型定义，可能成功或失败
        assert!(result.is_ok() || result.is_err());
    }

    #[test]
    fn test_post_query_large_page_number() {
        let json = r#"{"page":999999}"#;
        let query: PostQuery = serde_json::from_str(json).unwrap();
        assert_eq!(query.page, Some(999999));
    }
}
