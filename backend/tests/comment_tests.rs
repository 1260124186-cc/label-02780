#[cfg(test)]
mod tests {
    use rust_blog::models::comment::CreateCommentRequest;
    use rust_blog::errors::AppError;

    #[test]
    fn test_create_comment_request() {
        let json = r#"{"content":"Great post!","parent_id":null}"#;
        let req: CreateCommentRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.content, "Great post!");
        assert!(req.parent_id.is_none());
    }

    #[test]
    fn test_create_comment_with_parent() {
        let json = r#"{"content":"Reply","parent_id":1}"#;
        let req: CreateCommentRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.parent_id, Some(1));
    }

    #[test]
    fn test_app_error_display() {
        let err = AppError::NotFound("Post not found".to_string());
        assert_eq!(format!("{}", err), "Not Found: Post not found");

        let err = AppError::Unauthorized("Invalid token".to_string());
        assert_eq!(format!("{}", err), "Unauthorized: Invalid token");

        let err = AppError::Forbidden("Admin only".to_string());
        assert_eq!(format!("{}", err), "Forbidden: Admin only");
    }

    #[test]
    fn test_app_error_response() {
        use actix_web::ResponseError;

        let err = AppError::NotFound("Not found".to_string());
        let response = err.error_response();
        assert_eq!(response.status(), actix_web::http::StatusCode::NOT_FOUND);

        let err = AppError::Unauthorized("Unauthorized".to_string());
        let response = err.error_response();
        assert_eq!(response.status(), actix_web::http::StatusCode::UNAUTHORIZED);

        let err = AppError::BadRequest("Bad request".to_string());
        let response = err.error_response();
        assert_eq!(response.status(), actix_web::http::StatusCode::BAD_REQUEST);
    }

    #[test]
    fn test_bcrypt_password_hashing() {
        let password = "test_password_123";
        let hash = bcrypt::hash(password, 4).unwrap(); // Use low cost for tests
        assert!(bcrypt::verify(password, &hash).unwrap());
        assert!(!bcrypt::verify("wrong_password", &hash).unwrap());
    }

    #[test]
    fn test_slug_generation() {
        let title = "Hello World Post";
        let slug = slug::slugify(title);
        assert_eq!(slug, "hello-world-post");
    }

    #[test]
    fn test_slug_special_chars() {
        let title = "Rust 编程 & Web 开发";
        let slug = slug::slugify(title);
        assert!(!slug.contains(' '));
        assert!(!slug.contains('&'));
    }
}
