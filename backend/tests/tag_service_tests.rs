//! 标签服务单元测试
//! 测试标签相关的数据模型、验证逻辑和业务规则

#[cfg(test)]
mod tests {
    use rust_blog::models::tag::*;

    // ==================== NewTag 测试 ====================

    #[test]
    fn test_new_tag_deserialization() {
        let json = r#"{"name":"Rust","slug":"rust"}"#;
        let tag: NewTag = serde_json::from_str(json).unwrap();
        assert_eq!(tag.name, "Rust");
        assert_eq!(tag.slug, "rust");
    }

    #[test]
    fn test_new_tag_with_spaces_in_name() {
        let json = r#"{"name":"Web Development","slug":"web-development"}"#;
        let tag: NewTag = serde_json::from_str(json).unwrap();
        assert_eq!(tag.name, "Web Development");
        assert_eq!(tag.slug, "web-development");
    }

    // ==================== Tag 序列化测试 ====================

    #[test]
    fn test_tag_serialization() {
        let tag = Tag {
            id: 1,
            name: "JavaScript".to_string(),
            slug: "javascript".to_string(),
            created_at: chrono::Utc::now().naive_utc(),
        };

        let json = serde_json::to_string(&tag).unwrap();
        assert!(json.contains("\"id\":1"));
        assert!(json.contains("\"name\":\"JavaScript\""));
        assert!(json.contains("\"slug\":\"javascript\""));
    }

    #[test]
    fn test_tag_fields() {
        let tag = Tag {
            id: 5,
            name: "Python".to_string(),
            slug: "python".to_string(),
            created_at: chrono::Utc::now().naive_utc(),
        };
        assert_eq!(tag.id, 5);
        assert_eq!(tag.name, "Python");
        assert_eq!(tag.slug, "python");
    }

    // ==================== PostTag 关联测试 ====================

    #[test]
    fn test_post_tag_creation() {
        let post_tag = PostTag {
            post_id: 1,
            tag_id: 2,
        };
        assert_eq!(post_tag.post_id, 1);
        assert_eq!(post_tag.tag_id, 2);
    }

    #[test]
    fn test_post_tag_fields() {
        let post_tag = PostTag {
            post_id: 10,
            tag_id: 20,
        };
        assert_eq!(post_tag.post_id, 10);
        assert_eq!(post_tag.tag_id, 20);
    }

    #[test]
    fn test_multiple_post_tags() {
        let tags: Vec<PostTag> = vec![
            PostTag { post_id: 1, tag_id: 1 },
            PostTag { post_id: 1, tag_id: 2 },
            PostTag { post_id: 1, tag_id: 3 },
        ];
        
        assert_eq!(tags.len(), 3);
        assert!(tags.iter().all(|t| t.post_id == 1));
    }

    // ==================== Slug 生成测试 ====================

    #[test]
    fn test_tag_slug_simple() {
        let name = "Rust";
        let slug = slug::slugify(name);
        assert_eq!(slug, "rust");
    }

    #[test]
    fn test_tag_slug_with_spaces() {
        let name = "Machine Learning";
        let slug = slug::slugify(name);
        assert_eq!(slug, "machine-learning");
    }

    #[test]
    fn test_tag_slug_with_special_chars() {
        let name = "C#";
        let slug = slug::slugify(name);
        assert!(!slug.contains('#'));
    }

    #[test]
    fn test_tag_slug_with_plus() {
        let name = "C++";
        let slug = slug::slugify(name);
        assert!(!slug.contains('+'));
    }

    #[test]
    fn test_tag_slug_with_dot() {
        let name = ".NET";
        let slug = slug::slugify(name);
        assert!(!slug.contains('.'));
    }

    #[test]
    fn test_tag_slug_numeric() {
        let name = "ES6";
        let slug = slug::slugify(name);
        assert!(slug.contains("es6") || slug.contains("6"));
    }

    #[test]
    fn test_tag_slug_version_number() {
        let name = "Python 3.10";
        let slug = slug::slugify(name);
        assert!(slug.contains("python"));
    }

    // ==================== 边缘情况测试 ====================

    #[test]
    fn test_tag_empty_name() {
        let name = "";
        let slug = slug::slugify(name);
        assert!(slug.is_empty());
    }

    #[test]
    fn test_tag_whitespace_only() {
        let name = "   ";
        let slug = slug::slugify(name);
        assert!(slug.is_empty() || !slug.contains(' '));
    }

    #[test]
    fn test_tag_unicode_name() {
        let name = "日本語";
        let slug = slug::slugify(name);
        // Unicode 字符可能被转换或移除
        assert!(!slug.contains(' '));
    }

    #[test]
    fn test_tag_emoji_name() {
        let name = "🦀 Rust";
        let slug = slug::slugify(name);
        assert!(slug.contains("rust"));
    }

    #[test]
    fn test_tag_very_long_name() {
        let name = "A".repeat(100);
        let slug = slug::slugify(&name);
        assert!(!slug.is_empty());
    }

    #[test]
    fn test_tag_single_char() {
        let name = "R";
        let slug = slug::slugify(name);
        assert_eq!(slug, "r");
    }

    #[test]
    fn test_tag_hyphenated() {
        let name = "front-end";
        let slug = slug::slugify(name);
        assert_eq!(slug, "front-end");
    }

    #[test]
    fn test_tag_underscored() {
        let name = "snake_case";
        let slug = slug::slugify(name);
        // 下划线处理取决于 slug 库实现
        assert!(!slug.is_empty());
    }

    #[test]
    fn test_tag_mixed_case() {
        let name = "TypeScript";
        let slug = slug::slugify(name);
        assert_eq!(slug, "typescript");
    }

    #[test]
    fn test_tag_all_caps() {
        let name = "HTML";
        let slug = slug::slugify(name);
        assert_eq!(slug, "html");
    }

    // ==================== 标签集合测试 ====================

    #[test]
    fn test_tag_list_serialization() {
        let tags = vec![
            Tag {
                id: 1,
                name: "Rust".to_string(),
                slug: "rust".to_string(),
                created_at: chrono::Utc::now().naive_utc(),
            },
            Tag {
                id: 2,
                name: "Python".to_string(),
                slug: "python".to_string(),
                created_at: chrono::Utc::now().naive_utc(),
            },
        ];

        let json = serde_json::to_string(&tags).unwrap();
        assert!(json.starts_with('['));
        assert!(json.ends_with(']'));
        assert!(json.contains("Rust"));
        assert!(json.contains("Python"));
    }

    #[test]
    fn test_empty_tag_list() {
        let tags: Vec<Tag> = vec![];
        let json = serde_json::to_string(&tags).unwrap();
        assert_eq!(json, "[]");
    }

    // ==================== ID 边界测试 ====================

    #[test]
    fn test_tag_max_id() {
        let tag = Tag {
            id: i32::MAX,
            name: "Max".to_string(),
            slug: "max".to_string(),
            created_at: chrono::Utc::now().naive_utc(),
        };
        assert_eq!(tag.id, i32::MAX);
    }

    #[test]
    fn test_tag_min_positive_id() {
        let tag = Tag {
            id: 1,
            name: "First".to_string(),
            slug: "first".to_string(),
            created_at: chrono::Utc::now().naive_utc(),
        };
        assert_eq!(tag.id, 1);
    }

    // ==================== 常见编程语言标签测试 ====================

    #[test]
    fn test_common_programming_tags() {
        let languages = vec![
            ("JavaScript", "javascript"),
            ("TypeScript", "typescript"),
            ("Python", "python"),
            ("Rust", "rust"),
            ("Go", "go"),
            ("Java", "java"),
            ("Ruby", "ruby"),
            ("PHP", "php"),
            ("Swift", "swift"),
            ("Kotlin", "kotlin"),
        ];

        for (name, expected_slug) in languages {
            let slug = slug::slugify(name);
            assert_eq!(slug, expected_slug, "Failed for {}", name);
        }
    }

    #[test]
    fn test_framework_tags() {
        let frameworks = vec![
            "React",
            "Vue.js",
            "Angular",
            "Django",
            "Flask",
            "Express.js",
            "Spring Boot",
            "Ruby on Rails",
        ];

        for framework in frameworks {
            let slug = slug::slugify(framework);
            assert!(!slug.is_empty(), "Slug should not be empty for {}", framework);
            assert!(!slug.contains(' '), "Slug should not contain spaces for {}", framework);
        }
    }
}
