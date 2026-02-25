//! 统计服务和站点配置单元测试
//! 测试仪表盘统计、站点配置相关的数据模型和业务规则

#[cfg(test)]
mod tests {
    use rust_blog::services::stats_service::{DashboardStats, RecentPost};
    use rust_blog::models::site_config::*;

    // ==================== DashboardStats 测试 ====================

    #[test]
    fn test_dashboard_stats_serialization() {
        let stats = DashboardStats {
            total_users: 100,
            total_posts: 50,
            total_published_posts: 45,
            total_comments: 200,
            pending_comments: 10,
            total_views: 5000,
            recent_posts: vec![],
        };

        let json = serde_json::to_string(&stats).unwrap();
        assert!(json.contains("\"total_users\":100"));
        assert!(json.contains("\"total_posts\":50"));
        assert!(json.contains("\"total_published_posts\":45"));
        assert!(json.contains("\"total_comments\":200"));
        assert!(json.contains("\"pending_comments\":10"));
        assert!(json.contains("\"total_views\":5000"));
    }

    #[test]
    fn test_dashboard_stats_with_recent_posts() {
        let stats = DashboardStats {
            total_users: 10,
            total_posts: 5,
            total_published_posts: 3,
            total_comments: 20,
            pending_comments: 2,
            total_views: 100,
            recent_posts: vec![
                RecentPost {
                    id: 1,
                    title: "First Post".to_string(),
                    status: "published".to_string(),
                    view_count: 50,
                    created_at: chrono::Utc::now().naive_utc(),
                },
                RecentPost {
                    id: 2,
                    title: "Second Post".to_string(),
                    status: "draft".to_string(),
                    view_count: 0,
                    created_at: chrono::Utc::now().naive_utc(),
                },
            ],
        };

        let json = serde_json::to_string(&stats).unwrap();
        assert!(json.contains("First Post"));
        assert!(json.contains("Second Post"));
        assert!(json.contains("\"status\":\"published\""));
        assert!(json.contains("\"status\":\"draft\""));
    }

    #[test]
    fn test_dashboard_stats_zero_values() {
        let stats = DashboardStats {
            total_users: 0,
            total_posts: 0,
            total_published_posts: 0,
            total_comments: 0,
            pending_comments: 0,
            total_views: 0,
            recent_posts: vec![],
        };

        let json = serde_json::to_string(&stats).unwrap();
        assert!(json.contains("\"total_users\":0"));
        assert!(json.contains("\"total_views\":0"));
    }

    #[test]
    fn test_dashboard_stats_large_values() {
        let stats = DashboardStats {
            total_users: 1_000_000,
            total_posts: 500_000,
            total_published_posts: 450_000,
            total_comments: 10_000_000,
            pending_comments: 1000,
            total_views: 1_000_000_000,
            recent_posts: vec![],
        };

        assert_eq!(stats.total_users, 1_000_000);
        assert_eq!(stats.total_views, 1_000_000_000);
    }

    // ==================== RecentPost 测试 ====================

    #[test]
    fn test_recent_post_serialization() {
        let post = RecentPost {
            id: 1,
            title: "Test Post".to_string(),
            status: "published".to_string(),
            view_count: 100,
            created_at: chrono::Utc::now().naive_utc(),
        };

        let json = serde_json::to_string(&post).unwrap();
        assert!(json.contains("\"id\":1"));
        assert!(json.contains("\"title\":\"Test Post\""));
        assert!(json.contains("\"view_count\":100"));
    }

    #[test]
    fn test_recent_post_draft_status() {
        let post = RecentPost {
            id: 2,
            title: "Draft Post".to_string(),
            status: "draft".to_string(),
            view_count: 0,
            created_at: chrono::Utc::now().naive_utc(),
        };

        assert_eq!(post.status, "draft");
        assert_eq!(post.view_count, 0);
    }

    #[test]
    fn test_recent_post_high_view_count() {
        let post = RecentPost {
            id: 3,
            title: "Popular Post".to_string(),
            status: "published".to_string(),
            view_count: i32::MAX,
            created_at: chrono::Utc::now().naive_utc(),
        };

        assert_eq!(post.view_count, i32::MAX);
    }

    // ==================== SiteConfig 测试 ====================

    #[test]
    fn test_site_config_serialization() {
        let config = SiteConfig {
            id: 1,
            key: "site_name".to_string(),
            value: "My Blog".to_string(),
            updated_at: chrono::Utc::now().naive_utc(),
        };

        let json = serde_json::to_string(&config).unwrap();
        assert!(json.contains("\"key\":\"site_name\""));
        assert!(json.contains("\"value\":\"My Blog\""));
    }

    #[test]
    fn test_site_config_boolean_value() {
        let config = SiteConfig {
            id: 2,
            key: "registration_enabled".to_string(),
            value: "true".to_string(),
            updated_at: chrono::Utc::now().naive_utc(),
        };

        assert_eq!(config.value, "true");
        // 可以解析为布尔值
        let bool_value: bool = config.value.parse().unwrap();
        assert!(bool_value);
    }

    #[test]
    fn test_site_config_numeric_value() {
        let config = SiteConfig {
            id: 3,
            key: "posts_per_page".to_string(),
            value: "10".to_string(),
            updated_at: chrono::Utc::now().naive_utc(),
        };

        let num_value: i32 = config.value.parse().unwrap();
        assert_eq!(num_value, 10);
    }

    #[test]
    fn test_site_config_empty_value() {
        let config = SiteConfig {
            id: 4,
            key: "site_description".to_string(),
            value: "".to_string(),
            updated_at: chrono::Utc::now().naive_utc(),
        };

        assert!(config.value.is_empty());
    }

    #[test]
    fn test_site_config_json_value() {
        let config = SiteConfig {
            id: 5,
            key: "social_links".to_string(),
            value: r#"{"twitter":"@myblog","github":"myblog"}"#.to_string(),
            updated_at: chrono::Utc::now().naive_utc(),
        };

        // 可以解析为 JSON
        let parsed: serde_json::Value = serde_json::from_str(&config.value).unwrap();
        assert_eq!(parsed["twitter"], "@myblog");
    }

    // ==================== ConfigItem 测试 ====================

    #[test]
    fn test_config_item_deserialization() {
        let json = r#"{"key":"test_key","value":"test_value"}"#;
        let item: ConfigItem = serde_json::from_str(json).unwrap();
        assert_eq!(item.key, "test_key");
        assert_eq!(item.value, "test_value");
    }

    #[test]
    fn test_config_item_serialization() {
        let item = ConfigItem {
            key: "site_name".to_string(),
            value: "My Blog".to_string(),
        };
        let json = serde_json::to_string(&item).unwrap();
        assert!(json.contains("site_name"));
        assert!(json.contains("My Blog"));
    }

    // ==================== UpdateSiteConfigRequest 测试 ====================

    #[test]
    fn test_update_site_config_request() {
        let json = r#"{"configs":[{"key":"site_name","value":"New Name"},{"key":"site_desc","value":"New Desc"}]}"#;
        let req: UpdateSiteConfigRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.configs.len(), 2);
        assert_eq!(req.configs[0].key, "site_name");
        assert_eq!(req.configs[1].value, "New Desc");
    }

    #[test]
    fn test_update_site_config_request_empty() {
        let json = r#"{"configs":[]}"#;
        let req: UpdateSiteConfigRequest = serde_json::from_str(json).unwrap();
        assert!(req.configs.is_empty());
    }

    #[test]
    fn test_update_site_config_request_single() {
        let json = r#"{"configs":[{"key":"maintenance_mode","value":"false"}]}"#;
        let req: UpdateSiteConfigRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.configs.len(), 1);
        assert_eq!(req.configs[0].key, "maintenance_mode");
    }

    // ==================== 常见站点配置键测试 ====================

    #[test]
    fn test_common_config_keys() {
        let common_keys = vec![
            "site_name",
            "site_description",
            "site_keywords",
            "registration_enabled",
            "comment_moderation",
            "posts_per_page",
            "allow_comments",
            "maintenance_mode",
        ];

        for key in common_keys {
            let config = SiteConfig {
                id: 1,
                key: key.to_string(),
                value: "test".to_string(),
                updated_at: chrono::Utc::now().naive_utc(),
            };
            assert!(!config.key.is_empty());
        }
    }

    // ==================== 统计计算测试 ====================

    #[test]
    fn test_published_posts_ratio() {
        let stats = DashboardStats {
            total_users: 10,
            total_posts: 100,
            total_published_posts: 75,
            total_comments: 50,
            pending_comments: 5,
            total_views: 1000,
            recent_posts: vec![],
        };

        let ratio = stats.total_published_posts as f64 / stats.total_posts as f64;
        assert!((ratio - 0.75).abs() < 0.001);
    }

    #[test]
    fn test_pending_comments_ratio() {
        let stats = DashboardStats {
            total_users: 10,
            total_posts: 50,
            total_published_posts: 45,
            total_comments: 100,
            pending_comments: 20,
            total_views: 500,
            recent_posts: vec![],
        };

        let pending_ratio = stats.pending_comments as f64 / stats.total_comments as f64;
        assert!((pending_ratio - 0.2).abs() < 0.001);
    }

    #[test]
    fn test_average_views_per_post() {
        let stats = DashboardStats {
            total_users: 10,
            total_posts: 50,
            total_published_posts: 50,
            total_comments: 100,
            pending_comments: 10,
            total_views: 5000,
            recent_posts: vec![],
        };

        let avg_views = stats.total_views / stats.total_posts;
        assert_eq!(avg_views, 100);
    }

    // ==================== 边缘情况测试 ====================

    #[test]
    fn test_stats_with_no_posts() {
        let stats = DashboardStats {
            total_users: 5,
            total_posts: 0,
            total_published_posts: 0,
            total_comments: 0,
            pending_comments: 0,
            total_views: 0,
            recent_posts: vec![],
        };

        assert_eq!(stats.total_posts, 0);
        assert!(stats.recent_posts.is_empty());
    }

    #[test]
    fn test_stats_all_posts_draft() {
        let stats = DashboardStats {
            total_users: 10,
            total_posts: 20,
            total_published_posts: 0,
            total_comments: 0,
            pending_comments: 0,
            total_views: 0,
            recent_posts: vec![],
        };

        assert_eq!(stats.total_published_posts, 0);
        assert!(stats.total_posts > stats.total_published_posts);
    }

    #[test]
    fn test_stats_all_comments_pending() {
        let stats = DashboardStats {
            total_users: 10,
            total_posts: 20,
            total_published_posts: 15,
            total_comments: 50,
            pending_comments: 50,
            total_views: 100,
            recent_posts: vec![],
        };

        assert_eq!(stats.total_comments, stats.pending_comments);
    }

    #[test]
    fn test_recent_posts_limit() {
        let mut recent_posts = Vec::new();
        for i in 1..=5 {
            recent_posts.push(RecentPost {
                id: i,
                title: format!("Post {}", i),
                status: "published".to_string(),
                view_count: i * 10,
                created_at: chrono::Utc::now().naive_utc(),
            });
        }

        let stats = DashboardStats {
            total_users: 10,
            total_posts: 100,
            total_published_posts: 80,
            total_comments: 200,
            pending_comments: 10,
            total_views: 5000,
            recent_posts,
        };

        assert_eq!(stats.recent_posts.len(), 5);
    }
}
