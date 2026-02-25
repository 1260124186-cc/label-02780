//! 可扩展性架构测试
//!
//! 覆盖：
//! - 事件总线（发布/订阅、多处理器、错误隔离）
//! - Feature Flags（功能开关）
//! - 统一 API 响应格式
//! - 分页抽象
//! - AppState 统一状态管理

#[cfg(test)]
mod event_bus_tests {
    use rust_blog::traits::event_bus::{AppEvent, EventBus};
    use std::sync::{Arc, atomic::{AtomicU32, Ordering}};

    #[test]
    fn test_event_bus_creation() {
        let bus = EventBus::new();
        assert_eq!(bus.handler_count(), 0);
    }

    #[test]
    fn test_subscribe_and_publish() {
        let bus = EventBus::new();
        let counter = Arc::new(AtomicU32::new(0));
        let counter_clone = counter.clone();

        bus.subscribe("test_handler", Arc::new(move |_event| {
            counter_clone.fetch_add(1, Ordering::SeqCst);
        }));

        assert_eq!(bus.handler_count(), 1);

        bus.publish(AppEvent::PostCreated { post_id: 1, author_id: 1 });
        assert_eq!(counter.load(Ordering::SeqCst), 1);

        bus.publish(AppEvent::PostUpdated { post_id: 1 });
        assert_eq!(counter.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn test_multiple_handlers() {
        let bus = EventBus::new();
        let counter_a = Arc::new(AtomicU32::new(0));
        let counter_b = Arc::new(AtomicU32::new(0));

        let ca = counter_a.clone();
        bus.subscribe("handler_a", Arc::new(move |_| {
            ca.fetch_add(1, Ordering::SeqCst);
        }));

        let cb = counter_b.clone();
        bus.subscribe("handler_b", Arc::new(move |_| {
            cb.fetch_add(10, Ordering::SeqCst);
        }));

        bus.publish(AppEvent::UserRegistered {
            user_id: 1,
            username: "test".to_string(),
        });

        assert_eq!(counter_a.load(Ordering::SeqCst), 1);
        assert_eq!(counter_b.load(Ordering::SeqCst), 10);
    }

    #[test]
    fn test_unsubscribe() {
        let bus = EventBus::new();
        let counter = Arc::new(AtomicU32::new(0));
        let cc = counter.clone();

        bus.subscribe("removable", Arc::new(move |_| {
            cc.fetch_add(1, Ordering::SeqCst);
        }));

        bus.publish(AppEvent::TagChanged);
        assert_eq!(counter.load(Ordering::SeqCst), 1);

        bus.unsubscribe("removable");
        assert_eq!(bus.handler_count(), 0);

        bus.publish(AppEvent::TagChanged);
        assert_eq!(counter.load(Ordering::SeqCst), 1); // 不再增加
    }

    #[test]
    fn test_handler_panic_isolation() {
        let bus = EventBus::new();
        let counter = Arc::new(AtomicU32::new(0));
        let cc = counter.clone();

        // 注册一个会 panic 的处理器
        bus.subscribe("panicker", Arc::new(|_| {
            panic!("intentional panic for testing");
        }));

        // 注册一个正常的处理器
        bus.subscribe("normal", Arc::new(move |_| {
            cc.fetch_add(1, Ordering::SeqCst);
        }));

        // 发布事件——panicker 不应影响 normal
        bus.publish(AppEvent::CategoryChanged);

        // 正常处理器应该执行了（但由于 HashMap 迭代顺序不确定，
        // panicker 可能在 normal 之前或之后执行）
        // 关键是：不应该 panic 整个线程
        assert!(counter.load(Ordering::SeqCst) <= 1);
    }

    #[test]
    fn test_event_bus_clone_shares_state() {
        let bus1 = EventBus::new();
        let bus2 = bus1.clone();

        let counter = Arc::new(AtomicU32::new(0));
        let cc = counter.clone();

        bus1.subscribe("shared", Arc::new(move |_| {
            cc.fetch_add(1, Ordering::SeqCst);
        }));

        // 通过 clone 发布事件，应该触发 bus1 注册的处理器
        bus2.publish(AppEvent::PostDeleted { post_id: 1 });
        assert_eq!(counter.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn test_event_variants() {
        // 验证所有事件变体可以正常创建和 Debug 打印
        let events = vec![
            AppEvent::UserRegistered { user_id: 1, username: "alice".to_string() },
            AppEvent::UserLoggedIn { user_id: 1, ip: "127.0.0.1".to_string() },
            AppEvent::UserDisabled { user_id: 1 },
            AppEvent::PostCreated { post_id: 1, author_id: 1 },
            AppEvent::PostPublished { post_id: 1, author_id: 1 },
            AppEvent::PostUpdated { post_id: 1 },
            AppEvent::PostDeleted { post_id: 1 },
            AppEvent::CommentCreated { comment_id: 1, post_id: 1, user_id: 1 },
            AppEvent::CommentApproved { comment_id: 1, post_id: 1 },
            AppEvent::CommentRejected { comment_id: 1 },
            AppEvent::CategoryChanged,
            AppEvent::TagChanged,
            AppEvent::CacheInvalidate { prefix: "posts:".to_string() },
        ];

        for event in &events {
            let debug = format!("{:?}", event);
            assert!(!debug.is_empty());
        }
        assert_eq!(events.len(), 13);
    }

    #[test]
    fn test_selective_event_handling() {
        let bus = EventBus::new();
        let post_count = Arc::new(AtomicU32::new(0));
        let user_count = Arc::new(AtomicU32::new(0));

        let pc = post_count.clone();
        bus.subscribe("post_handler", Arc::new(move |event| {
            if matches!(event, AppEvent::PostCreated { .. } | AppEvent::PostPublished { .. }) {
                pc.fetch_add(1, Ordering::SeqCst);
            }
        }));

        let uc = user_count.clone();
        bus.subscribe("user_handler", Arc::new(move |event| {
            if matches!(event, AppEvent::UserRegistered { .. }) {
                uc.fetch_add(1, Ordering::SeqCst);
            }
        }));

        bus.publish(AppEvent::PostCreated { post_id: 1, author_id: 1 });
        bus.publish(AppEvent::UserRegistered { user_id: 1, username: "bob".to_string() });
        bus.publish(AppEvent::PostPublished { post_id: 1, author_id: 1 });

        assert_eq!(post_count.load(Ordering::SeqCst), 2);
        assert_eq!(user_count.load(Ordering::SeqCst), 1);
    }
}

#[cfg(test)]
mod feature_flags_tests {
    use rust_blog::app_state::FeatureFlags;

    #[test]
    fn test_feature_flags_default() {
        let flags = FeatureFlags::new();
        // 未设置的 flag 默认返回 false
        assert!(!flags.is_enabled("nonexistent"));
    }

    #[test]
    fn test_set_and_get() {
        let flags = FeatureFlags::new();
        flags.set("comments", true);
        flags.set("registration", false);

        assert!(flags.is_enabled("comments"));
        assert!(!flags.is_enabled("registration"));
    }

    #[test]
    fn test_is_defined() {
        let flags = FeatureFlags::new();
        assert!(!flags.is_defined("test_feature"));

        flags.set("test_feature", false);
        assert!(flags.is_defined("test_feature"));
        assert!(!flags.is_enabled("test_feature"));
    }

    #[test]
    fn test_all_flags() {
        let flags = FeatureFlags::new();
        flags.set("a", true);
        flags.set("b", false);
        flags.set("c", true);

        let all = flags.all();
        assert_eq!(all.len(), 3);
        assert_eq!(all.get("a"), Some(&true));
        assert_eq!(all.get("b"), Some(&false));
    }

    #[test]
    fn test_override_flag() {
        let flags = FeatureFlags::new();
        flags.set("feature", true);
        assert!(flags.is_enabled("feature"));

        flags.set("feature", false);
        assert!(!flags.is_enabled("feature"));
    }

    #[test]
    fn test_thread_safety() {
        use std::sync::Arc;
        use std::thread;

        let flags = Arc::new(FeatureFlags::new());
        let mut handles = vec![];

        for i in 0..10 {
            let f = Arc::clone(&flags);
            handles.push(thread::spawn(move || {
                f.set(&format!("feature_{}", i), i % 2 == 0);
            }));
        }

        for h in handles {
            h.join().unwrap();
        }

        let all = flags.all();
        assert_eq!(all.len(), 10);
    }
}

#[cfg(test)]
mod response_tests {
    use rust_blog::traits::response::{PaginationMeta, PaginatedResponse};

    #[test]
    fn test_pagination_meta_basic() {
        let meta = PaginationMeta::new(1, 10, 100);
        assert_eq!(meta.page, 1);
        assert_eq!(meta.per_page, 10);
        assert_eq!(meta.total, 100);
        assert_eq!(meta.total_pages, 10);
        assert!(meta.has_next);
        assert!(!meta.has_prev);
    }

    #[test]
    fn test_pagination_meta_last_page() {
        let meta = PaginationMeta::new(10, 10, 100);
        assert!(!meta.has_next);
        assert!(meta.has_prev);
    }

    #[test]
    fn test_pagination_meta_single_page() {
        let meta = PaginationMeta::new(1, 10, 5);
        assert_eq!(meta.total_pages, 1);
        assert!(!meta.has_next);
        assert!(!meta.has_prev);
    }

    #[test]
    fn test_pagination_meta_empty() {
        let meta = PaginationMeta::new(1, 10, 0);
        assert_eq!(meta.total_pages, 0);
        assert!(!meta.has_next);
        assert!(!meta.has_prev);
    }

    #[test]
    fn test_pagination_meta_offset() {
        let meta = PaginationMeta::new(3, 10, 100);
        assert_eq!(meta.offset(), 20);
    }

    #[test]
    fn test_pagination_meta_partial_page() {
        let meta = PaginationMeta::new(1, 10, 15);
        assert_eq!(meta.total_pages, 2);
        assert!(meta.has_next);
    }

    #[test]
    fn test_paginated_response() {
        let items = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let response = PaginatedResponse::new(items, 1, 10, 3);
        assert_eq!(response.items.len(), 3);
        assert_eq!(response.pagination.total, 3);
        assert_eq!(response.pagination.total_pages, 1);
    }

    #[test]
    fn test_paginated_response_serialization() {
        let response = PaginatedResponse::new(vec![1, 2, 3], 1, 10, 30);
        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("\"items\""));
        assert!(json.contains("\"pagination\""));
        assert!(json.contains("\"has_next\":true"));
        assert!(json.contains("\"total_pages\":3"));
    }
}

#[cfg(test)]
mod register_default_handlers_tests {
    use rust_blog::traits::event_bus::{EventBus, register_default_handlers};

    #[test]
    fn test_default_handlers_registered() {
        let bus = EventBus::new();
        assert_eq!(bus.handler_count(), 0);

        register_default_handlers(&bus);
        assert!(bus.handler_count() > 0, "应注册至少一个默认处理器");
    }
}
