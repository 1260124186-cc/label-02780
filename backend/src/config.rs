//! 应用配置模块
//!
//! 从环境变量加载应用配置，支持 `.env` 文件（通过 dotenv）。
//! 必填项（DATABASE_URL、JWT_SECRET）缺失时会 panic，确保启动时就发现配置问题。

use std::env;

/// 应用全局配置
///
/// 通过 `web::Data<Config>` 注入到 Actix-web 的应用状态中，
/// 所有 Handler 都可以通过依赖注入获取。
#[derive(Clone)]
pub struct Config {
    /// 服务监听地址（Docker 中应设为 "0.0.0.0"）
    pub server_host: String,
    /// 服务监听端口
    pub server_port: u16,
    /// PostgreSQL 连接串
    pub database_url: String,
    /// JWT 签名密钥（生产环境务必使用强随机密钥）
    pub jwt_secret: String,
    /// JWT Token 默认有效期（小时）
    pub jwt_expiration_hours: i64,
    /// "记住我" Token 有效期（天）
    pub jwt_remember_me_days: i64,
    /// 站点名称（用于页面标题和模板渲染）
    pub site_name: String,
    /// 站点 URL（用于生成完整链接）
    pub site_url: String,

    // ===== 安全配置 =====

    /// CORS 允许的来源列表（逗号分隔），为空则允许所有来源（仅开发环境）
    pub cors_allowed_origins: Vec<String>,
    /// 全局 API 请求频率限制：每个 IP 每分钟最大请求数
    pub rate_limit_per_minute: u32,
    /// 登录接口频率限制：每个 IP 每分钟最大登录尝试次数
    pub login_rate_limit_per_minute: u32,
    /// 请求体最大大小（字节），默认 2MB
    pub max_request_body_size: usize,
    /// 密码最小长度
    pub password_min_length: usize,
    /// 是否要求密码包含大写字母
    pub password_require_uppercase: bool,
    /// 是否要求密码包含数字
    pub password_require_digit: bool,
    /// 是否要求密码包含特殊字符
    pub password_require_special: bool,
    /// 是否启用 HTTPS（影响 Cookie 的 Secure 属性）
    pub secure_cookies: bool,
}

impl Config {
    /// 从环境变量加载配置
    ///
    /// 优先读取 `.env` 文件，然后从系统环境变量获取。
    /// DATABASE_URL 和 JWT_SECRET 为必填项，缺失时 panic。
    pub fn from_env() -> Self {
        dotenv::dotenv().ok();

        let cors_origins_str = env::var("CORS_ALLOWED_ORIGINS").unwrap_or_default();
        let cors_allowed_origins: Vec<String> = if cors_origins_str.is_empty() {
            Vec::new()
        } else {
            cors_origins_str.split(',').map(|s| s.trim().to_string()).collect()
        };

        Config {
            server_host: env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            server_port: env::var("SERVER_PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()
                .expect("SERVER_PORT must be a number"),
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL must be set"),
            jwt_secret: env::var("JWT_SECRET").expect("JWT_SECRET must be set"),
            jwt_expiration_hours: env::var("JWT_EXPIRATION_HOURS")
                .unwrap_or_else(|_| "24".to_string())
                .parse()
                .expect("JWT_EXPIRATION_HOURS must be a number"),
            jwt_remember_me_days: env::var("JWT_REMEMBER_ME_DAYS")
                .unwrap_or_else(|_| "7".to_string())
                .parse()
                .expect("JWT_REMEMBER_ME_DAYS must be a number"),
            site_name: env::var("SITE_NAME").unwrap_or_else(|_| "RustBlog".to_string()),
            site_url: env::var("SITE_URL").unwrap_or_else(|_| "http://localhost:8080".to_string()),
            cors_allowed_origins,
            rate_limit_per_minute: env::var("RATE_LIMIT_PER_MINUTE")
                .unwrap_or_else(|_| "60".to_string())
                .parse()
                .expect("RATE_LIMIT_PER_MINUTE must be a number"),
            login_rate_limit_per_minute: env::var("LOGIN_RATE_LIMIT_PER_MINUTE")
                .unwrap_or_else(|_| "10".to_string())
                .parse()
                .expect("LOGIN_RATE_LIMIT_PER_MINUTE must be a number"),
            max_request_body_size: env::var("MAX_REQUEST_BODY_SIZE")
                .unwrap_or_else(|_| "2097152".to_string()) // 2MB
                .parse()
                .expect("MAX_REQUEST_BODY_SIZE must be a number"),
            password_min_length: env::var("PASSWORD_MIN_LENGTH")
                .unwrap_or_else(|_| "8".to_string())
                .parse()
                .expect("PASSWORD_MIN_LENGTH must be a number"),
            password_require_uppercase: env::var("PASSWORD_REQUIRE_UPPERCASE")
                .unwrap_or_else(|_| "true".to_string())
                .parse()
                .unwrap_or(true),
            password_require_digit: env::var("PASSWORD_REQUIRE_DIGIT")
                .unwrap_or_else(|_| "true".to_string())
                .parse()
                .unwrap_or(true),
            password_require_special: env::var("PASSWORD_REQUIRE_SPECIAL")
                .unwrap_or_else(|_| "false".to_string())
                .parse()
                .unwrap_or(false),
            secure_cookies: env::var("SECURE_COOKIES")
                .unwrap_or_else(|_| "false".to_string())
                .parse()
                .unwrap_or(false),
        }
    }
}
