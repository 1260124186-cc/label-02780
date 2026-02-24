#[cfg(test)]
mod tests {
    use rust_blog::middleware::auth::{create_token, validate_token};
    use rust_blog::utils::markdown::{generate_excerpt, markdown_to_html};

    const TEST_SECRET: &str = "test-secret-key-for-testing";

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
}
