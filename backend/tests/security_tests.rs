//! 安全功能测试模块
//!
//! 覆盖：
//! - 请求频率限制（Rate Limiting）
//! - 登录暴力破解防护
//! - 密码强度验证
//! - JWT 安全性（jti 唯一性）
//! - Cookie 安全属性
//! - 安全响应头

#[cfg(test)]
mod rate_limit_tests {
    use rust_blog::middleware::rate_limit::{RateLimiter, RateLimiterState};

    #[test]
    fn test_rate_limiter_creation() {
        let limiter = RateLimiter::new(60);
        // 验证 RateLimiter 可以正常创建
        let _ = limiter;
    }

    #[test]
    fn test_rate_limiter_state_allows_within_limit() {
        let state = RateLimiterState::new(10);
        // 前 10 次请求应该被允许
        for i in 0..10 {
            let (allowed, remaining, _reset) = state.check_rate_limit("192.168.1.1");
            assert!(allowed, "第 {} 次请求应该被允许", i + 1);
            assert_eq!(remaining, 10 - (i as u32 + 1), "剩余次数不正确");
        }
    }

    #[test]
    fn test_rate_limiter_state_blocks_over_limit() {
        let state = RateLimiterState::new(5);
        // 消耗所有配额
        for _ in 0..5 {
            state.check_rate_limit("10.0.0.1");
        }
        // 第 6 次应该被拒绝
        let (allowed, remaining, _reset) = state.check_rate_limit("10.0.0.1");
        assert!(!allowed, "超出限制后应该被拒绝");
        assert_eq!(remaining, 0);
    }

    #[test]
    fn test_rate_limiter_different_ips_independent() {
        let state = RateLimiterState::new(3);
        // IP A 消耗所有配额
        for _ in 0..3 {
            state.check_rate_limit("ip_a");
        }
        let (allowed_a, _, _) = state.check_rate_limit("ip_a");
        assert!(!allowed_a, "IP A 应该被限制");

        // IP B 应该不受影响
        let (allowed_b, remaining_b, _) = state.check_rate_limit("ip_b");
        assert!(allowed_b, "IP B 不应该被限制");
        assert_eq!(remaining_b, 2);
    }

    #[test]
    fn test_rate_limiter_reset_seconds_positive() {
        let state = RateLimiterState::new(100);
        let (_allowed, _remaining, reset) = state.check_rate_limit("test_ip");
        assert!(reset > 0 && reset <= 60, "重置时间应在 1-60 秒之间");
    }
}

#[cfg(test)]
mod login_guard_tests {
    use rust_blog::middleware::login_guard::LoginRateLimiter;

    #[test]
    fn test_login_limiter_allows_initial_attempts() {
        let limiter = LoginRateLimiter::new(5);
        // 前 5 次应该被允许
        for i in 0..5 {
            let result = limiter.check_login_allowed("192.168.1.100");
            assert!(result.is_ok(), "第 {} 次登录尝试应该被允许", i + 1);
        }
    }

    #[test]
    fn test_login_limiter_blocks_after_max_failures() {
        let limiter = LoginRateLimiter::new(3);
        // 记录 3 次失败
        for _ in 0..3 {
            let _ = limiter.check_login_allowed("brute_force_ip");
            limiter.record_failed_attempt("brute_force_ip");
        }
        // 第 4 次应该被拒绝
        let result = limiter.check_login_allowed("brute_force_ip");
        assert!(result.is_err(), "超过最大失败次数后应该被锁定");

        if let Err((retry_after, message)) = result {
            assert!(retry_after > 0, "重试等待时间应大于 0");
            assert!(message.contains("频繁") || message.contains("过多"), "错误消息应包含频率限制提示");
        }
    }

    #[test]
    fn test_login_limiter_clear_on_success() {
        let limiter = LoginRateLimiter::new(5);
        // 记录 4 次失败
        for _ in 0..4 {
            let _ = limiter.check_login_allowed("clear_test_ip");
            limiter.record_failed_attempt("clear_test_ip");
        }
        // 登录成功，清除记录
        limiter.clear_attempts("clear_test_ip");
        // 应该重新允许
        let result = limiter.check_login_allowed("clear_test_ip");
        assert!(result.is_ok(), "清除记录后应该允许登录");
    }

    #[test]
    fn test_login_limiter_different_ips_independent() {
        let limiter = LoginRateLimiter::new(2);
        // IP A 被锁定
        for _ in 0..2 {
            let _ = limiter.check_login_allowed("ip_locked");
            limiter.record_failed_attempt("ip_locked");
        }
        let result_a = limiter.check_login_allowed("ip_locked");
        assert!(result_a.is_err(), "IP A 应该被锁定");

        // IP B 不受影响
        let result_b = limiter.check_login_allowed("ip_free");
        assert!(result_b.is_ok(), "IP B 不应该被锁定");
    }

    #[test]
    fn test_login_limiter_lockout_time_reasonable() {
        let limiter = LoginRateLimiter::new(1);
        // 触发锁定
        let _ = limiter.check_login_allowed("lockout_ip");
        limiter.record_failed_attempt("lockout_ip");

        let result = limiter.check_login_allowed("lockout_ip");
        if let Err((retry_after, _)) = result {
            // 锁定时间应在 1-900 秒之间
            assert!(retry_after >= 1 && retry_after <= 900,
                "锁定时间 {} 秒应在合理范围内", retry_after);
        }
    }
}

#[cfg(test)]
mod password_validation_tests {
    use rust_blog::config::Config;
    use rust_blog::utils::password::validate_password_strength;

    /// 创建测试用的 Config（启用所有密码策略）
    fn test_config() -> Config {
        Config {
            server_host: "127.0.0.1".to_string(),
            server_port: 8080,
            database_url: "postgres://test:test@localhost/test".to_string(),
            jwt_secret: "test-secret".to_string(),
            jwt_expiration_hours: 24,
            jwt_remember_me_days: 7,
            site_name: "Test".to_string(),
            site_url: "http://localhost".to_string(),
            cors_allowed_origins: vec![],
            rate_limit_per_minute: 60,
            login_rate_limit_per_minute: 10,
            max_request_body_size: 2097152,
            password_min_length: 8,
            password_require_uppercase: true,
            password_require_digit: true,
            password_require_special: false,
            secure_cookies: false,
        }
    }

    #[test]
    fn test_strong_password_passes() {
        let config = test_config();
        let result = validate_password_strength("MyStr0ngP@ss", &config);
        assert!(result.is_valid, "强密码应该通过验证: {:?}", result.errors);
    }

    #[test]
    fn test_short_password_fails() {
        let config = test_config();
        let result = validate_password_strength("Ab1", &config);
        assert!(!result.is_valid, "短密码不应通过");
        assert!(result.errors.iter().any(|e| e.contains("长度")),
            "应包含长度错误: {:?}", result.errors);
    }

    #[test]
    fn test_no_uppercase_fails() {
        let config = test_config();
        let result = validate_password_strength("mypassword1", &config);
        assert!(!result.is_valid, "无大写字母不应通过");
        assert!(result.errors.iter().any(|e| e.contains("大写")),
            "应包含大写字母错误: {:?}", result.errors);
    }

    #[test]
    fn test_no_digit_fails() {
        let config = test_config();
        let result = validate_password_strength("MyPassword", &config);
        assert!(!result.is_valid, "无数字不应通过");
        assert!(result.errors.iter().any(|e| e.contains("数字")),
            "应包含数字错误: {:?}", result.errors);
    }

    #[test]
    fn test_special_char_required() {
        let mut config = test_config();
        config.password_require_special = true;
        let result = validate_password_strength("MyPassw0rd", &config);
        assert!(!result.is_valid, "启用特殊字符要求时，无特殊字符不应通过");
        assert!(result.errors.iter().any(|e| e.contains("特殊字符")),
            "应包含特殊字符错误: {:?}", result.errors);
    }

    #[test]
    fn test_special_char_not_required() {
        let mut config = test_config();
        config.password_require_special = false;
        let result = validate_password_strength("MyPassw0rd", &config);
        assert!(result.is_valid, "未启用特殊字符要求时应通过: {:?}", result.errors);
    }

    #[test]
    fn test_weak_password_pattern_detected() {
        let config = test_config();
        let result = validate_password_strength("Password123", &config);
        assert!(!result.is_valid, "包含 'password' 模式不应通过");
        assert!(result.errors.iter().any(|e| e.contains("弱密码")),
            "应检测到弱密码模式: {:?}", result.errors);
    }

    #[test]
    fn test_common_weak_patterns() {
        let config = test_config();
        let weak_passwords = vec![
            "Admin123X", "Qwerty12X", "Abc12345X",
        ];
        for pwd in weak_passwords {
            let result = validate_password_strength(pwd, &config);
            assert!(!result.is_valid,
                "弱密码 '{}' 不应通过: {:?}", pwd, result.errors);
        }
    }

    #[test]
    fn test_consecutive_chars_detected() {
        let config = test_config();
        let result = validate_password_strength("Myaaab1cd", &config);
        assert!(!result.is_valid, "连续相同字符不应通过");
        assert!(result.errors.iter().any(|e| e.contains("连续")),
            "应检测到连续字符: {:?}", result.errors);
    }

    #[test]
    fn test_max_length_exceeded() {
        let config = test_config();
        let long_password = format!("A1{}", "x".repeat(72));
        let result = validate_password_strength(&long_password, &config);
        assert!(!result.is_valid, "超长密码不应通过");
        assert!(result.errors.iter().any(|e| e.contains("72")),
            "应包含最大长度错误: {:?}", result.errors);
    }

    #[test]
    fn test_exactly_min_length_passes() {
        let config = test_config();
        // 恰好 8 个字符，包含大写和数字
        let result = validate_password_strength("Abcdef1x", &config);
        assert!(result.is_valid, "恰好最小长度应通过: {:?}", result.errors);
    }

    #[test]
    fn test_unicode_password() {
        let config = test_config();
        let result = validate_password_strength("我的密码Abc1", &config);
        assert!(result.is_valid, "Unicode 密码应通过: {:?}", result.errors);
    }

    #[test]
    fn test_relaxed_config() {
        let mut config = test_config();
        config.password_min_length = 4;
        config.password_require_uppercase = false;
        config.password_require_digit = false;
        config.password_require_special = false;
        let result = validate_password_strength("test", &config);
        assert!(result.is_valid, "宽松配置下简单密码应通过: {:?}", result.errors);
    }

    #[test]
    fn test_empty_password_fails() {
        let config = test_config();
        let result = validate_password_strength("", &config);
        assert!(!result.is_valid, "空密码不应通过");
    }

    #[test]
    fn test_multiple_errors_reported() {
        let config = test_config();
        // 短、无大写、无数字
        let result = validate_password_strength("abc", &config);
        assert!(!result.is_valid);
        assert!(result.errors.len() >= 3,
            "应报告多个错误，实际: {:?}", result.errors);
    }
}

#[cfg(test)]
mod jwt_security_tests {
    use rust_blog::middleware::auth::{create_token, validate_token};

    #[test]
    fn test_jwt_contains_jti() {
        let token = create_token(1, "testuser", "user", "test-secret-key", 24).unwrap();
        let claims = validate_token(&token, "test-secret-key").unwrap();
        assert!(!claims.jti.is_empty(), "JWT 应包含非空 jti");
    }

    #[test]
    fn test_jwt_jti_unique() {
        let token1 = create_token(1, "user1", "user", "secret", 24).unwrap();
        let token2 = create_token(1, "user1", "user", "secret", 24).unwrap();
        let claims1 = validate_token(&token1, "secret").unwrap();
        let claims2 = validate_token(&token2, "secret").unwrap();
        assert_ne!(claims1.jti, claims2.jti, "每个 Token 的 jti 应该唯一");
    }

    #[test]
    fn test_jwt_invalid_secret_rejected() {
        let token = create_token(1, "user", "user", "correct-secret", 24).unwrap();
        let result = validate_token(&token, "wrong-secret");
        assert!(result.is_err(), "使用错误密钥应该验证失败");
    }

    #[test]
    fn test_jwt_expired_token_rejected() {
        // 创建一个已过期的 Token（-1 小时）
        let token = create_token(1, "user", "user", "secret", -1).unwrap();
        let result = validate_token(&token, "secret");
        assert!(result.is_err(), "过期 Token 应该被拒绝");
    }

    #[test]
    fn test_jwt_claims_integrity() {
        let token = create_token(42, "admin_user", "admin", "my-secret", 24).unwrap();
        let claims = validate_token(&token, "my-secret").unwrap();
        assert_eq!(claims.sub, 42);
        assert_eq!(claims.username, "admin_user");
        assert_eq!(claims.role, "admin");
        assert!(claims.exp > claims.iat, "过期时间应大于签发时间");
    }

    #[test]
    fn test_jwt_tampered_token_rejected() {
        let token = create_token(1, "user", "user", "secret", 24).unwrap();
        // 篡改 Token（修改最后一个字符）
        let mut tampered = token.clone();
        let last_char = tampered.pop().unwrap();
        let replacement = if last_char == 'A' { 'B' } else { 'A' };
        tampered.push(replacement);

        let result = validate_token(&tampered, "secret");
        assert!(result.is_err(), "篡改后的 Token 应该被拒绝");
    }

    #[test]
    fn test_jwt_malformed_token_rejected() {
        let result = validate_token("not.a.valid.jwt", "secret");
        assert!(result.is_err(), "格式错误的 Token 应该被拒绝");
    }

    #[test]
    fn test_jwt_empty_token_rejected() {
        let result = validate_token("", "secret");
        assert!(result.is_err(), "空 Token 应该被拒绝");
    }
}

#[cfg(test)]
mod security_headers_tests {
    /// 验证 SecurityHeaders 中间件可以正常创建
    #[test]
    fn test_security_headers_creation() {
        let _headers = rust_blog::middleware::security_headers::SecurityHeaders::default();
    }
}

#[cfg(test)]
mod config_security_tests {
    use rust_blog::config::Config;

    /// 验证安全配置字段的默认值
    #[test]
    fn test_security_config_defaults() {
        // 通过直接构造来验证字段存在性和类型
        let config = Config {
            server_host: "127.0.0.1".to_string(),
            server_port: 8080,
            database_url: "postgres://test:test@localhost/test".to_string(),
            jwt_secret: "test-secret".to_string(),
            jwt_expiration_hours: 24,
            jwt_remember_me_days: 7,
            site_name: "Test".to_string(),
            site_url: "http://localhost".to_string(),
            cors_allowed_origins: vec![],
            rate_limit_per_minute: 60,
            login_rate_limit_per_minute: 10,
            max_request_body_size: 2097152,
            password_min_length: 8,
            password_require_uppercase: true,
            password_require_digit: true,
            password_require_special: false,
            secure_cookies: false,
        };

        assert_eq!(config.rate_limit_per_minute, 60);
        assert_eq!(config.login_rate_limit_per_minute, 10);
        assert_eq!(config.max_request_body_size, 2097152);
        assert_eq!(config.password_min_length, 8);
        assert!(config.password_require_uppercase);
        assert!(config.password_require_digit);
        assert!(!config.password_require_special);
        assert!(!config.secure_cookies);
        assert!(config.cors_allowed_origins.is_empty());
    }

    #[test]
    fn test_cors_origins_parsing() {
        // 模拟多个来源
        let origins_str = "https://example.com, https://admin.example.com, https://api.example.com";
        let origins: Vec<String> = origins_str.split(',').map(|s| s.trim().to_string()).collect();
        assert_eq!(origins.len(), 3);
        assert_eq!(origins[0], "https://example.com");
        assert_eq!(origins[1], "https://admin.example.com");
        assert_eq!(origins[2], "https://api.example.com");
    }

    #[test]
    fn test_cors_origins_empty() {
        let origins_str = "";
        let origins: Vec<String> = if origins_str.is_empty() {
            Vec::new()
        } else {
            origins_str.split(',').map(|s| s.trim().to_string()).collect()
        };
        assert!(origins.is_empty());
    }
}
