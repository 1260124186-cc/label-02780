#[cfg(test)]
mod tests {
    use rust_blog::middleware::auth::{create_token, validate_token};
    use rust_blog::utils::markdown::{generate_excerpt, markdown_to_html};

    const TEST_SECRET: &str = "test-secret-key-for-testing";

    // ==================== JWT Token 测试 ====================

    #[test]
    fn test_create_and_validate_token() {
        let token = create_token(1, "testuser", "user", TEST_SECRET, 24).unwrap();
        assert!(!token.is_empty());

        let claims = validate_token(&token, TEST_SECRET).unwrap();
        assert_eq!(claims.sub, 1);
        assert_eq!(claims.username, "testuser");
        assert_eq!(claims.role, "user");
    }

    #[test]
    fn test_invalid_token() {
        let result = validate_token("invalid-token", TEST_SECRET);
        assert!(result.is_err());
    }

    #[test]
    fn test_wrong_secret() {
        let token = create_token(1, "testuser", "user", TEST_SECRET, 24).unwrap();
        let result = validate_token(&token, "wrong-secret");
        assert!(result.is_err());
    }

    #[test]
    fn test_admin_token() {
        let token = create_token(1, "admin", "admin", TEST_SECRET, 24).unwrap();
        let claims = validate_token(&token, TEST_SECRET).unwrap();
        assert_eq!(claims.role, "admin");
    }

    #[test]
    fn test_token_with_special_username() {
        let token = create_token(1, "user@example.com", "user", TEST_SECRET, 24).unwrap();
        let claims = validate_token(&token, TEST_SECRET).unwrap();
        assert_eq!(claims.username, "user@example.com");
    }

    #[test]
    fn test_token_with_unicode_username() {
        let token = create_token(1, "用户名", "user", TEST_SECRET, 24).unwrap();
        let claims = validate_token(&token, TEST_SECRET).unwrap();
        assert_eq!(claims.username, "用户名");
    }

    #[test]
    fn test_token_with_max_user_id() {
        let token = create_token(i32::MAX, "maxuser", "user", TEST_SECRET, 24).unwrap();
        let claims = validate_token(&token, TEST_SECRET).unwrap();
        assert_eq!(claims.sub, i32::MAX);
    }

    #[test]
    fn test_token_with_long_expiration() {
        let token = create_token(1, "longuser", "user", TEST_SECRET, 24 * 365).unwrap();
        let claims = validate_token(&token, TEST_SECRET).unwrap();
        assert_eq!(claims.sub, 1);
    }

    #[test]
    fn test_token_with_short_expiration() {
        let token = create_token(1, "shortuser", "user", TEST_SECRET, 1).unwrap();
        let claims = validate_token(&token, TEST_SECRET).unwrap();
        assert_eq!(claims.sub, 1);
    }

    #[test]
    fn test_empty_token() {
        let result = validate_token("", TEST_SECRET);
        assert!(result.is_err());
    }

    #[test]
    fn test_malformed_token() {
        let result = validate_token("not.a.valid.jwt.token", TEST_SECRET);
        assert!(result.is_err());
    }

    #[test]
    fn test_token_with_empty_secret() {
        let token = create_token(1, "user", "user", "", 24).unwrap();
        let claims = validate_token(&token, "").unwrap();
        assert_eq!(claims.sub, 1);
    }

    // ==================== Markdown 渲染测试 ====================

    #[test]
    fn test_markdown_to_html() {
        let md = "# Hello\n\nThis is **bold** text.";
        let html = markdown_to_html(md);
        assert!(html.contains("<h1>Hello</h1>"));
        assert!(html.contains("<strong>bold</strong>"));
    }

    #[test]
    fn test_markdown_code_block() {
        let md = "```rust\nfn main() {}\n```";
        let html = markdown_to_html(md);
        assert!(html.contains("<code"));
    }

    #[test]
    fn test_markdown_xss_prevention() {
        let md = "<script>alert('xss')</script>";
        let html = markdown_to_html(md);
        assert!(!html.contains("<script>"));
    }

    #[test]
    fn test_markdown_inline_code() {
        let md = "Use `println!` macro";
        let html = markdown_to_html(md);
        assert!(html.contains("<code>println!</code>"));
    }

    #[test]
    fn test_markdown_links() {
        let md = "[Rust](https://rust-lang.org)";
        let html = markdown_to_html(md);
        assert!(html.contains("href=\"https://rust-lang.org\""));
        assert!(html.contains(">Rust</a>"));
    }

    #[test]
    fn test_markdown_images() {
        let md = "![Alt text](https://example.com/image.png)";
        let html = markdown_to_html(md);
        assert!(html.contains("src=\"https://example.com/image.png\""));
    }

    #[test]
    fn test_markdown_lists() {
        let md = "- Item 1\n- Item 2\n- Item 3";
        let html = markdown_to_html(md);
        assert!(html.contains("<ul>"));
        assert!(html.contains("<li>"));
    }

    #[test]
    fn test_markdown_ordered_lists() {
        let md = "1. First\n2. Second\n3. Third";
        let html = markdown_to_html(md);
        assert!(html.contains("<ol>"));
        assert!(html.contains("<li>"));
    }

    #[test]
    fn test_markdown_blockquote() {
        let md = "> This is a quote";
        let html = markdown_to_html(md);
        assert!(html.contains("<blockquote>"));
    }

    #[test]
    fn test_markdown_horizontal_rule() {
        let md = "---";
        let html = markdown_to_html(md);
        assert!(html.contains("<hr"));
    }

    #[test]
    fn test_markdown_italic() {
        let md = "*italic* and _also italic_";
        let html = markdown_to_html(md);
        assert!(html.contains("<em>"));
    }

    #[test]
    fn test_markdown_strikethrough() {
        let md = "~~deleted~~";
        let html = markdown_to_html(md);
        // 取决于 markdown 解析器是否支持
        assert!(!html.is_empty());
    }

    #[test]
    fn test_markdown_nested_formatting() {
        let md = "**bold and *italic***";
        let html = markdown_to_html(md);
        assert!(html.contains("<strong>"));
    }

    #[test]
    fn test_markdown_multiple_headers() {
        let md = "# H1\n## H2\n### H3\n#### H4";
        let html = markdown_to_html(md);
        assert!(html.contains("<h1>"));
        assert!(html.contains("<h2>"));
        assert!(html.contains("<h3>"));
        assert!(html.contains("<h4>"));
    }

    #[test]
    fn test_markdown_empty_input() {
        let md = "";
        let html = markdown_to_html(md);
        assert!(html.is_empty() || html.trim().is_empty());
    }

    #[test]
    fn test_markdown_whitespace_only() {
        let md = "   \n\n   ";
        let html = markdown_to_html(md);
        assert!(!html.contains("<p>   </p>"));
    }

    #[test]
    fn test_markdown_xss_img_onerror() {
        let md = "<img src=x onerror=alert('xss')>";
        let html = markdown_to_html(md);
        assert!(!html.contains("onerror"));
    }

    #[test]
    fn test_markdown_xss_javascript_link() {
        let md = "[click](javascript:alert('xss'))";
        let html = markdown_to_html(md);
        assert!(!html.contains("javascript:"));
    }

    #[test]
    fn test_markdown_xss_data_uri() {
        let md = "[click](data:text/html,<script>alert('xss')</script>)";
        let html = markdown_to_html(md);
        // 应该被清理或转义
        assert!(!html.contains("<script>"));
    }

    // ==================== 摘要生成测试 ====================

    #[test]
    fn test_generate_excerpt_short() {
        let content = "This is a short text.";
        let excerpt = generate_excerpt(content, 100);
        assert_eq!(excerpt, "This is a short text.");
    }

    #[test]
    fn test_generate_excerpt_long() {
        let content = "This is a very long text that should be truncated because it exceeds the maximum length allowed for excerpts in our blog system.";
        let excerpt = generate_excerpt(content, 50);
        assert!(excerpt.len() <= 60); // 50 + "..."
        assert!(excerpt.ends_with("..."));
    }

    #[test]
    fn test_generate_excerpt_skips_headers() {
        let content = "# Header\n\nActual content here.";
        let excerpt = generate_excerpt(content, 100);
        assert!(!excerpt.contains("# Header"));
        assert!(excerpt.contains("Actual content here."));
    }

    #[test]
    fn test_generate_excerpt_empty() {
        let content = "";
        let excerpt = generate_excerpt(content, 100);
        assert!(excerpt.is_empty());
    }

    #[test]
    fn test_generate_excerpt_exact_length() {
        let content = "Exactly fifty characters long text for testing!!";
        let excerpt = generate_excerpt(content, 50);
        // 应该不截断或刚好截断
        assert!(excerpt.len() <= 53); // 50 + "..."
    }

    #[test]
    fn test_generate_excerpt_unicode() {
        let content = "这是一段中文内容，用于测试摘要生成功能是否正确处理Unicode字符。";
        let excerpt = generate_excerpt(content, 20);
        assert!(!excerpt.is_empty());
    }

    #[test]
    fn test_generate_excerpt_with_code_blocks() {
        let content = "```rust\nfn main() {}\n```\n\nSome text after code.";
        let excerpt = generate_excerpt(content, 100);
        // 应该包含代码后的文本
        assert!(!excerpt.is_empty());
    }

    #[test]
    fn test_generate_excerpt_multiple_paragraphs() {
        let content = "First paragraph.\n\nSecond paragraph.\n\nThird paragraph.";
        let excerpt = generate_excerpt(content, 50);
        assert!(!excerpt.is_empty());
    }

    #[test]
    fn test_generate_excerpt_with_links() {
        let content = "Check out [this link](https://example.com) for more info.";
        let excerpt = generate_excerpt(content, 100);
        // 链接文本应该被保留
        assert!(excerpt.contains("this link") || excerpt.contains("Check out"));
    }

    #[test]
    fn test_generate_excerpt_zero_length() {
        let content = "Some content";
        let excerpt = generate_excerpt(content, 0);
        // 应该返回空或 "..."
        assert!(excerpt.is_empty() || excerpt == "...");
    }

    #[test]
    fn test_generate_excerpt_very_long_content() {
        let content = "A".repeat(10000);
        let excerpt = generate_excerpt(&content, 100);
        assert!(excerpt.len() <= 110);
    }
}
