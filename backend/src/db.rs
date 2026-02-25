//! 数据库连接池模块
//!
//! 使用 r2d2 管理 PostgreSQL 连接池，提供高效的连接复用。
//! 每次 HTTP 请求通过 `pool.get()` 获取连接，请求结束自动归还。

use diesel::pg::PgConnection;
use diesel::r2d2::{self, ConnectionManager};
use std::time::Duration;

/// 数据库连接池类型别名
pub type DbPool = r2d2::Pool<ConnectionManager<PgConnection>>;

/// 连接池配置
pub struct PoolConfig {
    /// 最大连接数（默认 10）
    pub max_size: u32,
    /// 最小空闲连接数（默认 2）
    pub min_idle: Option<u32>,
    /// 获取连接超时时间（秒，默认 30）
    pub connection_timeout_secs: u64,
    /// 空闲连接最大存活时间（秒，默认 600 = 10 分钟）
    pub idle_timeout_secs: Option<u64>,
    /// 连接最大存活时间（秒，默认 1800 = 30 分钟）
    pub max_lifetime_secs: Option<u64>,
}

impl Default for PoolConfig {
    fn default() -> Self {
        Self {
            max_size: 10,
            min_idle: Some(2),
            connection_timeout_secs: 30,
            idle_timeout_secs: Some(600),
            max_lifetime_secs: Some(1800),
        }
    }
}

/// 创建数据库连接池
///
/// 使用默认配置创建连接池。
/// 连接失败时 panic（确保启动时就发现数据库配置问题）。
pub fn establish_connection_pool(database_url: &str) -> DbPool {
    establish_connection_pool_with_config(database_url, PoolConfig::default())
}

/// 使用自定义配置创建数据库连接池
///
/// # 配置说明
/// - `max_size` — 最大连接数，根据数据库和应用负载调整
/// - `min_idle` — 最小空闲连接数，减少冷启动延迟
/// - `connection_timeout` — 获取连接超时，防止请求无限等待
/// - `idle_timeout` — 空闲连接回收时间，释放不必要的数据库资源
/// - `max_lifetime` — 连接最大存活时间，防止长连接导致的数据库端问题
pub fn establish_connection_pool_with_config(database_url: &str, config: PoolConfig) -> DbPool {
    let manager = ConnectionManager::<PgConnection>::new(database_url);

    let mut builder = r2d2::Pool::builder()
        .max_size(config.max_size)
        .connection_timeout(Duration::from_secs(config.connection_timeout_secs));

    if let Some(min_idle) = config.min_idle {
        builder = builder.min_idle(Some(min_idle));
    }

    if let Some(idle_timeout) = config.idle_timeout_secs {
        builder = builder.idle_timeout(Some(Duration::from_secs(idle_timeout)));
    }

    if let Some(max_lifetime) = config.max_lifetime_secs {
        builder = builder.max_lifetime(Some(Duration::from_secs(max_lifetime)));
    }

    builder
        .build(manager)
        .expect("Failed to create database connection pool")
}
