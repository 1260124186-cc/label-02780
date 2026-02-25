//! 分类服务单元测试
//! 测试分类相关的数据模型、验证逻辑和业务规则

#[cfg(test)]
mod tests {
    use rust_blog::models::category::*;

    // ==================== NewCategory 测试 ====================

    #[test]
    fn test_new_category_deserialization() {
        let json = r#"{"name":"Technology","slug":"technology","description":"Tech articles"}"#;
        let cat: NewCategory = serde_json::from_str(json).unwrap();
        assert_eq!(cat.name, "Technology");
        assert_eq!(cat.slug, "technology");
        assert_eq!(cat.description, Some("Tech articles".to_string()));
    }

    #[test]
    fn test_new_category_without_description() {
        let json = r#"{"name":"News","slug":"news"}"#;
        let cat: NewCategory = serde_json::from_str(json).unwrap();
        assert_eq!(cat.name, "News");
        assert_eq!(cat.slug, "news");
        assert!(cat.description.is_none());
    }

    #[test]
    fn test_new_category_with_null_description() {
        let json = r#"{"name":"Sports","slug":"sports","description":null}"#;
        let cat: NewCategory = serde_json::from_str(json).unwrap();
        assert!(cat.description.is_none());
    }

    #[test]
    fn test_new_category_empty_description() {
        let json = r#"{"name":"Empty","slug":"empty","description":""}"#;
        let cat: NewCategory = serde_json::from_str(json).unwrap();
        assert_eq!(cat.description, Some("".to_string()));
    }

    // ==================== UpdateCategory 测试 ====================

    #[test]
    fn test_update_category_all_fields() {
        let json = r#"{"name":"Updated Name","slug":"updated-slug","description":"Updated description"}"#;
        let update: UpdateCategory = serde_json::from_str(json).unwrap();
        assert_eq!(update.name, Some("Updated Name".to_string()));
        assert_eq!(update.slug, Some("updated-slug".to_string()));
        assert_eq!(update.description, Some("Updated description".to_string()));
    }

    #[test]
    fn test_update_category_partial_name_only() {
        let json = r#"{"name":"New Name"}"#;
        let update: UpdateCategory = serde_json::from_str(json).unwrap();
        assert_eq!(update.name, Some("New Name".to_string()));
        assert!(update.slug.is_none());
        assert!(update.description.is_none());
    }

    #[test]
    fn test_update_category_partial_slug_only() {
        let json = r#"{"slug":"new-slug"}"#;
        let update: UpdateCategory = serde_json::from_str(json).unwrap();
        assert!(update.name.is_none());
        assert_eq!(update.slug, Some("new-slug".to_string()));
    }

    #[test]
    fn test_update_category_clear_description() {
        let json = r#"{"description":null}"#;
        let update: UpdateCategory = serde_json::from_str(json).unwrap();
        assert!(update.description.is_none()); // null 反序列化为 None
    }

    #[test]
    fn test_update_category_empty_object() {
        let json = r#"{}"#;
        let update: UpdateCategory = serde_json::from_str(json).unwrap();
        assert!(update.name.is_none());
        assert!(update.slug.is_none());
        assert!(update.description.is_none());
    }

    // ==================== Slug 生成测试 ====================

    #[test]
    fn test_slug_from_simple_name() {
        let name = "Technology";
        let slug = slug::slugify(name);
        assert_eq!(slug, "technology");
    }

    #[test]
    fn test_slug_from_name_with_spaces() {
        let name = "Web Development";
        let slug = slug::slugify(name);
        assert_eq!(slug, "web-development");
    }

    #[test]
    fn test_slug_from_name_with_special_chars() {
        let name = "C++ & Rust Programming!";
        let slug = slug::slugify(name);
        assert!(!slug.contains('&'));
        assert!(!slug.contains('!'));
        assert!(!slug.contains('+'));
    }

    #[test]
    fn test_slug_from_chinese_name() {
        let name = "技术文章";
        let slug = slug::slugify(name);
        // 中文会被转换或移除
        assert!(!slug.contains(' '));
    }

    #[test]
    fn test_slug_from_mixed_language() {
        let name = "Rust 编程指南";
        let slug = slug::slugify(name);
        assert!(slug.contains("rust"));
    }

    #[test]
    fn test_slug_preserves_numbers() {
        let name = "Top 10 Tips";
        let slug = slug::slugify(name);
        assert!(slug.contains("10"));
    }

    #[test]
    fn test_slug_multiple_spaces() {
        let name = "Multiple   Spaces   Here";
        let slug = slug::slugify(name);
        assert!(!slug.contains("  ")); // 不应有连续空格
        assert!(!slug.contains("--")); // 不应有连续连字符
    }

    #[test]
    fn test_slug_leading_trailing_spaces() {
        let name = "  Trimmed Name  ";
        let slug = slug::slugify(name);
        assert!(!slug.starts_with('-'));
        assert!(!slug.ends_with('-'));
    }

    // ==================== Category 序列化测试 ====================

    #[test]
    fn test_category_serialization() {
        let cat = Category {
            id: 1,
            name: "Test Category".to_string(),
            slug: "test-category".to_string(),
            description: Some("A test category".to_string()),
            created_at: chrono::Utc::now().naive_utc(),
        };

        let json = serde_json::to_string(&cat).unwrap();
        assert!(json.contains("\"id\":1"));
        assert!(json.contains("\"name\":\"Test Category\""));
        assert!(json.contains("\"slug\":\"test-category\""));
        assert!(json.contains("A test category"));
    }

    #[test]
    fn test_category_without_description_serialization() {
        let cat = Category {
            id: 2,
            name: "No Desc".to_string(),
            slug: "no-desc".to_string(),
            description: None,
            created_at: chrono::Utc::now().naive_utc(),
        };

        let json = serde_json::to_string(&cat).unwrap();
        assert!(json.contains("\"description\":null"));
    }

    // ==================== 边缘情况测试 ====================

    #[test]
    fn test_category_name_with_emoji() {
        let name = "🚀 Rocket Science";
        let slug = slug::slugify(name);
        assert!(slug.contains("rocket"));
    }

    #[test]
    fn test_category_very_long_name() {
        let name = "A".repeat(200);
        let slug = slug::slugify(&name);
        assert!(!slug.is_empty());
    }

    #[test]
    fn test_category_single_char_name() {
        let name = "A";
        let slug = slug::slugify(name);
        assert_eq!(slug, "a");
    }

    #[test]
    fn test_category_numeric_name() {
        let name = "2024";
        let slug = slug::slugify(name);
        assert_eq!(slug, "2024");
    }

    #[test]
    fn test_category_hyphenated_name() {
        let name = "Front-End Development";
        let slug = slug::slugify(name);
        assert!(slug.contains("front"));
        assert!(slug.contains("end"));
    }

    #[test]
    fn test_category_underscore_name() {
        let name = "snake_case_name";
        let slug = slug::slugify(name);
        // 下划线可能被保留或转换
        assert!(!slug.is_empty());
    }

    // ==================== 分类层级测试（如果支持） ====================

    #[test]
    fn test_category_id_types() {
        let cat = Category {
            id: i32::MAX,
            name: "Max ID".to_string(),
            slug: "max-id".to_string(),
            description: None,
            created_at: chrono::Utc::now().naive_utc(),
        };
        assert_eq!(cat.id, i32::MAX);
    }

    #[test]
    fn test_category_created_at_format() {
        let now = chrono::Utc::now().naive_utc();
        let cat = Category {
            id: 1,
            name: "Test".to_string(),
            slug: "test".to_string(),
            description: None,
            created_at: now,
        };
        
        let json = serde_json::to_string(&cat).unwrap();
        // 确保日期被正确序列化
        assert!(json.contains("created_at"));
    }
}
