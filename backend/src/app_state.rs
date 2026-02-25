//! 应用状态统一管理模块
//!
//! 将所有共享状态聚合到 `AppState` 中，替代分散的 `web::Data<T>` 注入。
//! 新增共享状态只需修改此结构体，无需修改 main.rs 中的多处 `app_data` 调用。
//!
//! 同时提供 Feature Flag 机制，支持运行时功能开关。

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use crate::config::Config;
use crate::db::DbPool;
use crate::middleware::login_guard::LoginRateLimiter;
use crate::models::category::Category;
use crate::models::tag::Tag;
use crate::services::stats_service::DashboardStats;
use crate::traits::event_bus::EventBus;
use crate::utils::cache::AppCache;

/// 应用全局状态
///
/// 通过 `web::Data<AppState>` 注入到所有 Handler 中。
/// 聚合了数据库连接池、配置、缓存、事件总线等所有共享资源。
///
/// 扩展新功能时，只需在此结构体中添加新字段，
/// 然后在 `AppState::new()` 中初始化即可。
#[derive(Clone)]
pub struct AppState {
    /// 数据库连接池
    pub pool: DbPool,
    /// 应用配置
    pub config: Config,
    /// 登录频率限制器
    pub login_limiter: LoginRateLimiter,
    /// 事件总线
    pub event_bus: EventBus,
    /// Feature Flags（运行时功能开关）
    pub features: FeatureFlags,

    // ===== 缓存实例 =====
    /// 分类列表缓存（TTL 5 分钟）
    pub category_cache: AppCache<Vec<Category>>,
    /// 标签列表缓存（TTL 5 分钟）
    pub tag_cache: AppCache<Vec<Tag>>,
    /// 仪表盘统计缓存（TTL 1 分钟）
    pub stats_cache: AppCache<DashboardStats>,
}

impl AppState {
    /// 从配置创建应用状态
    ///
    /// 初始化所有共享资源：连接池、缓存、事件总线、Feature Flags。
    pub fn new(config: Config, pool: DbPool) -> Self {
        let login_limiter = LoginRateLimiter::new(config.login_rate_limit_per_minute);
        let event_bus = EventBus::new();

        // 注册默认事件处理器
        crate::traits::event_bus::register_default_handlers(&event_bus);

        let features = FeatureFlags::from_config(&config);

        Self {
            pool,
            config,
            login_limiter,
            event_bus,
            features,
            category_cache: AppCache::new(std::time::Duration::from_secs(300)),
            tag_cache: AppCache::new(std::time::Duration::from_secs(300)),
            stats_cache: AppCache::new(std::time::Duration::from_secs(60)),
        }
    }
}

/// Feature Flags — 运行时功能开关
///
/// 支持通过环境变量或配置文件控制功能的启用/禁用，
/// 无需重新编译或重启服务。
///
/// 用法：
/// ```rust
/// if state.features.is_enabled("comments") {
///     // 评论功能已启用
/// }
/// ```
#[derive(Clone)]
pub struct FeatureFlags {
    flags: Arc<RwLock<HashMap<String, bool>>>,
}

impl FeatureFlags {
    /// 创建空的 Feature Flags
    pub fn new() -> Self {
        Self {
            flags: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// 从配置初始化 Feature Flags
    ///
    /// 读取 `FEATURE_*` 环境变量，如：
    /// - `FEATURE_COMMENTS=true` → 启用评论功能
    /// - `FEATURE_REGISTRATION=false` → 禁用注册功能
    pub fn from_config(_config: &Config) -> Self {
        let flags = Self::new();

        // 从环境变量加载 Feature Flags
        for (key, value) in std::env::vars() {
            if let Some(feature_name) = key.strip_prefix("FEATURE_") {
                let enabled = value.to_lowercase() == "true" || value == "1";
                flags.set(&feature_name.to_lowercase(), enabled);
                tracing::info!(
                    feature = %feature_name.to_lowercase(),
                    enabled,
                    "Feature Flag 已加载"
                );
            }
        }

        // 默认启用的功能
        let defaults = vec![
            ("comments", true),
            ("registration", true),
            ("search", true),
            ("cache", true),
        ];

        for (name, default) in defaults {
            if !flags.is_defined(name) {
                flags.set(name, default);
            }
        }

        flags
    }

    /// 检查功能是否启用
    pub fn is_enabled(&self, name: &str) -> bool {
        let flags = self.flags.read().unwrap();
        flags.get(name).copied().unwrap_or(false)
    }

    /// 检查功能是否已定义（不论启用还是禁用）
    pub fn is_defined(&self, name: &str) -> bool {
        let flags = self.flags.read().unwrap();
        flags.contains_key(name)
    }

    /// 设置功能开关
    pub fn set(&self, name: &str, enabled: bool) {
        let mut flags = self.flags.write().unwrap();
        flags.insert(name.to_string(), enabled);
    }

    /// 获取所有 Feature Flags 的快照
    pub fn all(&self) -> HashMap<String, bool> {
        let flags = self.flags.read().unwrap();
        flags.clone()
    }
}

impl Default for FeatureFlags {
    fn default() -> Self {
        Self::new()
    }
}
