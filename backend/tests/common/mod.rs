use rust_blog::config::Config;
use rust_blog::db::DbPool;

pub fn get_test_config() -> Config {
    Config {
        server_host: "127.0.0.1".to_string(),
        server_port: 8081,
        database_url: std::env::var("TEST_DATABASE_URL")
            .unwrap_or_else(|_| "postgres://rustblog:rustblog123@localhost:5432/rustblog_test".to_string()),
        jwt_secret: "test-secret-key-for-testing".to_string(),
        jwt_expiration_hours: 24,
        jwt_remember_me_days: 7,
        site_name: "TestBlog".to_string(),
        site_url: "http://localhost:8081".to_string(),
    }
}

pub fn get_test_pool(config: &Config) -> DbPool {
    rust_blog::db::establish_connection_pool(&config.database_url)
}
