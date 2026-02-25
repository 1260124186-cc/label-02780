//! 性能优化相关测试
//!
//! 覆盖：
//! - 内存缓存（TTL、失效、并发安全）
//! - 连接池配置
//! - 批量查询模式验证

#[cfg(test)]
mod cache_tests {
    use rust_blog::utils::cache::AppCache;
    use std::time::Duration;

    #[test]
    fn test_cache_set_and_get() {
        let cache = AppCache::<String>::new(Duration::from_secs(60));
        cache.set("key1", "value1".to_string(), None);
        assert_eq!(cache.get("key1"), Some("value1".to_string()));
    }

    #[test]
    fn test_cache_miss() {
        let cache = AppCache::<String>::new(Duration::from_secs(60));
        assert_eq!(cache.get("nonexistent"), None);
    }

    #[test]
    fn test_cache_expiration() {
        let cache = AppCache::<String>::new(Duration::from_millis(50));
        cache.set("key", "value".to_string(), None);
        assert_eq!(cache.get("key"), Some("value".to_string()));

        // 等待过期
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(cache.get("key"), None);
    }

    #[test]
    fn test_cache_custom_ttl() {
        let cache = AppCache::<String>::new(Duration::from_secs(60));
        // 使用自定义的短 TTL
        cache.set("short", "value".to_string(), Some(Duration::from_millis(50)));
        assert_eq!(cache.get("short"), Some("value".to_string()));

        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(cache.get("short"), None);
    }

    #[test]
    fn test_cache_invalidate() {
        let cache = AppCache::<String>::new(Duration::from_secs(60));
        cache.set("key", "value".to_string(), None);
        assert!(cache.get("key").is_some());

        cache.invalidate("key");
        assert_eq!(cache.get("key"), None);
    }

    #[test]
    fn test_cache_invalidate_prefix() {
        let cache = AppCache::<String>::new(Duration::from_secs(60));
        cache.set("categories:all", "cats".to_string(), None);
        cache.set("categories:1", "cat1".to_string(), None);
        cache.set("tags:all", "tags".to_string(), None);

        cache.invalidate_prefix("categories:");
        assert_eq!(cache.get("categories:all"), None);
        assert_eq!(cache.get("categories:1"), None);
        assert_eq!(cache.get("tags:all"), Some("tags".to_string()));
    }

    #[test]
    fn test_cache_clear() {
        let cache = AppCache::<String>::new(Duration::from_secs(60));
        cache.set("a", "1".to_string(), None);
        cache.set("b", "2".to_string(), None);

        cache.clear();
        assert_eq!(cache.get("a"), None);
        assert_eq!(cache.get("b"), None);
    }

    #[test]
    fn test_cache_overwrite() {
        let cache = AppCache::<String>::new(Duration::from_secs(60));
        cache.set("key", "old".to_string(), None);
        cache.set("key", "new".to_string(), None);
        assert_eq!(cache.get("key"), Some("new".to_string()));
    }

    #[test]
    fn test_cache_cleanup_expired() {
        let cache = AppCache::<String>::new(Duration::from_millis(50));
        cache.set("a", "1".to_string(), None);
        cache.set("b", "2".to_string(), Some(Duration::from_secs(60)));

        std::thread::sleep(Duration::from_millis(100));
        cache.cleanup_expired();

        // "a" 应该被清理，"b" 应该还在
        assert_eq!(cache.get("a"), None);
        assert_eq!(cache.get("b"), Some("2".to_string()));
    }

    #[test]
    fn test_cache_thread_safety() {
        use std::sync::Arc;
        use std::thread;

        let cache = Arc::new(AppCache::<i32>::new(Duration::from_secs(60)));
        let mut handles = vec![];

        // 多线程并发写入
        for i in 0..10 {
            let cache = Arc::clone(&cache);
            handles.push(thread::spawn(move || {
                cache.set(&format!("key_{}", i), i, None);
            }));
        }

        for h in handles {
            h.join().unwrap();
        }

        // 验证所有写入成功
        for i in 0..10 {
            assert_eq!(cache.get(&format!("key_{}", i)), Some(i));
        }
    }

    #[test]
    fn test_cache_clone_independence() {
        let cache1 = AppCache::<String>::new(Duration::from_secs(60));
        let cache2 = cache1.clone();

        cache1.set("shared", "value".to_string(), None);
        // clone 共享底层存储
        assert_eq!(cache2.get("shared"), Some("value".to_string()));
    }

    #[test]
    fn test_cache_with_vec_type() {
        let cache = AppCache::<Vec<String>>::new(Duration::from_secs(60));
        let data = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        cache.set("list", data.clone(), None);
        assert_eq!(cache.get("list"), Some(data));
    }
}

#[cfg(test)]
mod pool_config_tests {
    use rust_blog::db::PoolConfig;

    #[test]
    fn test_default_pool_config() {
        let config = PoolConfig::default();
        assert_eq!(config.max_size, 10);
        assert_eq!(config.min_idle, Some(2));
        assert_eq!(config.connection_timeout_secs, 30);
        assert_eq!(config.idle_timeout_secs, Some(600));
        assert_eq!(config.max_lifetime_secs, Some(1800));
    }

    #[test]
    fn test_custom_pool_config() {
        let config = PoolConfig {
            max_size: 20,
            min_idle: Some(5),
            connection_timeout_secs: 10,
            idle_timeout_secs: Some(300),
            max_lifetime_secs: Some(3600),
        };
        assert_eq!(config.max_size, 20);
        assert_eq!(config.min_idle, Some(5));
    }
}

#[cfg(test)]
mod stats_model_tests {
    use rust_blog::services::stats_service::{DashboardStats, RecentPost};

    #[test]
    fn test_dashboard_stats_clone() {
        let stats = DashboardStats {
            total_users: 10,
            total_posts: 50,
            total_published_posts: 30,
            total_comments: 100,
            pending_comments: 5,
            total_views: 5000,
            recent_posts: vec![
                RecentPost {
                    id: 1,
                    title: "Test Post".to_string(),
                    status: "published".to_string(),
                    view_count: 100,
                    created_at: chrono::Utc::now().naive_utc(),
                },
            ],
        };

        // 验证 Clone 可用（缓存需要）
        let cloned = stats.clone();
        assert_eq!(cloned.total_users, 10);
        assert_eq!(cloned.recent_posts.len(), 1);
    }

    #[test]
    fn test_dashboard_stats_serialization() {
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
        assert!(json.contains("total_users"));
        assert!(json.contains("recent_posts"));
    }
}

#[cfg(test)]
mod batch_query_pattern_tests {
    use std::collections::HashMap;

    /// 验证批量查询的 HashMap 构建模式正确性
    #[test]
    fn test_hashmap_batch_lookup() {
        // 模拟批量查询结果
        let users: Vec<(i32, String)> = vec![
            (1, "alice".to_string()),
            (2, "bob".to_string()),
            (3, "charlie".to_string()),
        ];

        let user_map: HashMap<i32, String> =
            users.into_iter().collect();

        assert_eq!(user_map.get(&1), Some(&"alice".to_string()));
        assert_eq!(user_map.get(&2), Some(&"bob".to_string()));
        assert_eq!(user_map.get(&99), None);
    }

    /// 验证 post_tags 多对多关系的内存组装模式
    #[test]
    fn test_post_tags_grouping() {
        // 模拟 post_tags 关联表查询结果
        let relations: Vec<(i32, i32)> = vec![
            (1, 10), (1, 20), (1, 30),  // post 1 有 3 个标签
            (2, 10), (2, 40),            // post 2 有 2 个标签
            (3, 20),                      // post 3 有 1 个标签
        ];

        let tag_names: HashMap<i32, String> = vec![
            (10, "Rust".to_string()),
            (20, "Web".to_string()),
            (30, "Backend".to_string()),
            (40, "Frontend".to_string()),
        ].into_iter().collect();

        // 构建 post_id -> Vec<tag_name> 映射
        let mut post_tags: HashMap<i32, Vec<String>> = HashMap::new();
        for (pid, tid) in &relations {
            if let Some(name) = tag_names.get(tid) {
                post_tags.entry(*pid).or_default().push(name.clone());
            }
        }

        assert_eq!(post_tags.get(&1).unwrap().len(), 3);
        assert_eq!(post_tags.get(&2).unwrap().len(), 2);
        assert_eq!(post_tags.get(&3).unwrap().len(), 1);
        assert!(post_tags.get(&1).unwrap().contains(&"Rust".to_string()));
    }

    /// 验证去重 ID 收集模式
    #[test]
    fn test_dedup_id_collection() {
        let posts_author_ids = vec![1, 2, 1, 3, 2, 1];
        let mut unique_ids: Vec<i32> = posts_author_ids.clone();
        unique_ids.sort();
        unique_ids.dedup();
        assert_eq!(unique_ids, vec![1, 2, 3]);
    }
}
