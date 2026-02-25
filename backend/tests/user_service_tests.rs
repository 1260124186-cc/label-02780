//! 用户服务单元测试
//! 测试用户相关的数据模型、验证逻辑和业务规则

#[cfg(test)]
mod tests {
    use rust_blog::models::user::*;
    use validator::Validate;

    // ==================== 用户注册验证测试 ====================

    #[test]
    fn test_register_request_valid() {
        let req = RegisterRequest {
            username: "validuser".to_string(),
            email: "valid@example.com".to_string(),
            password: "password123".to_string(),
        };
        assert!(req.validate().is_ok());
    }

    #[test]
    fn test_register_request_username_too_short() {
        let req = RegisterRequest {
            username: "ab".to_string(), // 少于3个字符
            email: "test@example.com".to_string(),
            password: "password123".to_string(),
        };
        let result = req.validate();
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert!(errors.field_errors().contains_key("username"));
    }

    #[test]
    fn test_register_request_username_too_long() {
        let req = RegisterRequest {
            username: "a".repeat(51), // 超过50个字符
            email: "test@example.com".to_string(),
            password: "password123".to_string(),
        };
        let result = req.validate();
        assert!(result.is_err());
    }

    #[test]
    fn test_register_request_username_boundary_min() {
        let req = RegisterRequest {
            username: "abc".to_string(), // 正好3个字符
            email: "test@example.com".to_string(),
            password: "password123".to_string(),
        };
        assert!(req.validate().is_ok());
    }

    #[test]
    fn test_register_request_username_boundary_max() {
        let req = RegisterRequest {
            username: "a".repeat(50), // 正好50个字符
            email: "test@example.com".to_string(),
            password: "password123".to_string(),
        };
        assert!(req.validate().is_ok());
    }

    #[test]
    fn test_register_request_invalid_email_no_at() {
        let req = RegisterRequest {
            username: "testuser".to_string(),
            email: "invalidemail.com".to_string(),
            password: "password123".to_string(),
        };
        let result = req.validate();
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert!(errors.field_errors().contains_key("email"));
    }

    #[test]
    fn test_register_request_invalid_email_no_domain() {
        let req = RegisterRequest {
            username: "testuser".to_string(),
            email: "test@".to_string(),
            password: "password123".to_string(),
        };
        assert!(req.validate().is_err());
    }

    #[test]
    fn test_register_request_invalid_email_empty() {
        let req = RegisterRequest {
            username: "testuser".to_string(),
            email: "".to_string(),
            password: "password123".to_string(),
        };
        assert!(req.validate().is_err());
    }

    #[test]
    fn test_register_request_password_too_short() {
        let req = RegisterRequest {
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: "12345".to_string(), // 少于6个字符
        };
        let result = req.validate();
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert!(errors.field_errors().contains_key("password"));
    }

    #[test]
    fn test_register_request_password_boundary_min() {
        let req = RegisterRequest {
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: "123456".to_string(), // 正好6个字符
        };
        assert!(req.validate().is_ok());
    }

    #[test]
    fn test_register_request_password_very_long() {
        let req = RegisterRequest {
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: "a".repeat(200), // 很长的密码
        };
        assert!(req.validate().is_ok());
    }

    #[test]
    fn test_register_request_all_fields_invalid() {
        let req = RegisterRequest {
            username: "ab".to_string(),
            email: "invalid".to_string(),
            password: "123".to_string(),
        };
        let result = req.validate();
        assert!(result.is_err());
        let errors = result.unwrap_err();
        // 应该有多个字段错误
        assert!(errors.field_errors().len() >= 2);
    }

    // ==================== 登录请求测试 ====================

    #[test]
    fn test_login_request_deserialization() {
        let json = r#"{"username_or_email":"testuser","password":"password123"}"#;
        let req: LoginRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.username_or_email, "testuser");
        assert_eq!(req.password, "password123");
        assert!(req.remember_me.is_none());
    }

    #[test]
    fn test_login_request_with_remember_me_true() {
        let json = r#"{"username_or_email":"test@example.com","password":"pass123","remember_me":true}"#;
        let req: LoginRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.remember_me, Some(true));
    }

    #[test]
    fn test_login_request_with_remember_me_false() {
        let json = r#"{"username_or_email":"test","password":"pass","remember_me":false}"#;
        let req: LoginRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.remember_me, Some(false));
    }

    #[test]
    fn test_login_request_with_email() {
        let json = r#"{"username_or_email":"user@domain.com","password":"secret"}"#;
        let req: LoginRequest = serde_json::from_str(json).unwrap();
        assert!(req.username_or_email.contains('@'));
    }

    // ==================== NewUser 模型测试 ====================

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
    fn test_new_user_fields() {
        let user = NewUser::new(
            "myuser".to_string(),
            "my@email.com".to_string(),
            "hash123".to_string(),
        );
        assert_eq!(user.username, "myuser");
        assert_eq!(user.email, "my@email.com");
        assert_eq!(user.password_hash, "hash123");
    }

    // ==================== UserResponse 测试 ====================

    #[test]
    fn test_user_response_excludes_password() {
        let response = UserResponse {
            id: 1,
            username: "testuser".to_string(),
            email: "test@test.com".to_string(),
            role: "user".to_string(),
            avatar: None,
            bio: None,
            is_active: true,
            created_at: chrono::Utc::now().naive_utc(),
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(!json.contains("password"));
        assert!(!json.contains("password_hash"));
        assert!(json.contains("username"));
        assert!(json.contains("email"));
    }

    #[test]
    fn test_user_response_with_avatar_and_bio() {
        let response = UserResponse {
            id: 2,
            username: "user2".to_string(),
            email: "user2@test.com".to_string(),
            role: "admin".to_string(),
            avatar: Some("https://example.com/avatar.png".to_string()),
            bio: Some("Hello, I am a developer".to_string()),
            is_active: true,
            created_at: chrono::Utc::now().naive_utc(),
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("avatar.png"));
        assert!(json.contains("developer"));
    }

    #[test]
    fn test_user_response_inactive_user() {
        let response = UserResponse {
            id: 3,
            username: "inactive".to_string(),
            email: "inactive@test.com".to_string(),
            role: "user".to_string(),
            avatar: None,
            bio: None,
            is_active: false,
            created_at: chrono::Utc::now().naive_utc(),
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("\"is_active\":false"));
    }

    // ==================== UpdateProfileRequest 测试 ====================

    #[test]
    fn test_update_profile_request_all_fields() {
        let json = r#"{"username":"newname","avatar":"https://new.avatar.png","bio":"New bio"}"#;
        let req: UpdateProfileRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.username, Some("newname".to_string()));
        assert_eq!(req.avatar, Some("https://new.avatar.png".to_string()));
        assert_eq!(req.bio, Some("New bio".to_string()));
    }

    #[test]
    fn test_update_profile_request_partial() {
        let json = r#"{"username":"onlyname"}"#;
        let req: UpdateProfileRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.username, Some("onlyname".to_string()));
        assert!(req.avatar.is_none());
        assert!(req.bio.is_none());
    }

    #[test]
    fn test_update_profile_request_clear_avatar() {
        let json = r#"{"avatar":null}"#;
        let req: UpdateProfileRequest = serde_json::from_str(json).unwrap();
        assert!(req.avatar.is_none()); // null 反序列化为 None
    }

    // ==================== AdminUpdateUserRequest 测试 ====================

    #[test]
    fn test_admin_update_user_request() {
        let json = r#"{"username":"admin_updated","email":"new@email.com","role":"admin","is_active":false}"#;
        let req: AdminUpdateUserRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.username, Some("admin_updated".to_string()));
        assert_eq!(req.email, Some("new@email.com".to_string()));
        assert_eq!(req.role, Some("admin".to_string()));
        assert_eq!(req.is_active, Some(false));
    }

    #[test]
    fn test_admin_update_user_request_partial() {
        let json = r#"{"is_active":true}"#;
        let req: AdminUpdateUserRequest = serde_json::from_str(json).unwrap();
        assert!(req.username.is_none());
        assert!(req.email.is_none());
        assert!(req.role.is_none());
        assert_eq!(req.is_active, Some(true));
    }

    // ==================== 密码哈希测试 ====================

    #[test]
    fn test_bcrypt_hash_and_verify() {
        let password = "secure_password_123";
        let hash = bcrypt::hash(password, 4).unwrap(); // 低成本用于测试
        
        assert!(bcrypt::verify(password, &hash).unwrap());
        assert!(!bcrypt::verify("wrong_password", &hash).unwrap());
    }

    #[test]
    fn test_bcrypt_different_hashes_same_password() {
        let password = "same_password";
        let hash1 = bcrypt::hash(password, 4).unwrap();
        let hash2 = bcrypt::hash(password, 4).unwrap();
        
        // 相同密码应该产生不同的哈希（因为盐不同）
        assert_ne!(hash1, hash2);
        // 但两个哈希都应该能验证原密码
        assert!(bcrypt::verify(password, &hash1).unwrap());
        assert!(bcrypt::verify(password, &hash2).unwrap());
    }

    #[test]
    fn test_bcrypt_empty_password() {
        let password = "";
        let hash = bcrypt::hash(password, 4).unwrap();
        assert!(bcrypt::verify(password, &hash).unwrap());
        assert!(!bcrypt::verify("not_empty", &hash).unwrap());
    }

    #[test]
    fn test_bcrypt_unicode_password() {
        let password = "密码测试123🔐";
        let hash = bcrypt::hash(password, 4).unwrap();
        assert!(bcrypt::verify(password, &hash).unwrap());
    }

    #[test]
    fn test_bcrypt_very_long_password() {
        // bcrypt 有72字节限制，测试边界情况
        let password = "a".repeat(100);
        let hash = bcrypt::hash(&password, 4).unwrap();
        assert!(bcrypt::verify(&password, &hash).unwrap());
    }

    // ==================== 角色验证测试 ====================

    #[test]
    fn test_user_roles() {
        let roles = vec!["user", "admin"];
        for role in roles {
            let response = UserResponse {
                id: 1,
                username: "test".to_string(),
                email: "test@test.com".to_string(),
                role: role.to_string(),
                avatar: None,
                bio: None,
                is_active: true,
                created_at: chrono::Utc::now().naive_utc(),
            };
            assert!(response.role == "user" || response.role == "admin");
        }
    }
}
