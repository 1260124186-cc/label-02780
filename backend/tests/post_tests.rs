#[cfg(test)]
mod tests {
    use rust_blog::models::user::{NewUser, RegisterRequest, UserResponse};
    use rust_blog::models::post::CreatePostRequest;
    use rust_blog::models::category::NewCategory;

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
    fn test_new_category_serialization() {
        let json = r#"{"name":"Tech","slug":"tech","description":"Technology articles"}"#;
        let cat: NewCategory = serde_json::from_str(json).unwrap();
        assert_eq!(cat.name, "Tech");
        assert_eq!(cat.slug, "tech");
    }
}
