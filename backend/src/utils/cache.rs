//! 内存缓存模块
//!
//! 提供基于 TTL（Time-To-Live）的内存缓存，用于缓存低频变更的数据，
//! 减少数据库查询次数。
//!
//! 特性：
//! - 线程安全（Arc<Mutex>）
//! - 自动过期（基于 Instant 时间戳）
//! - 泛型支持（可缓存任意 Clone 类型）
//! - 手动失效（写操作后主动清除缓存）

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// 缓存条目：值 + 过期时间
#[derive(Clone)]
struct CacheEntry<V: Clone> {
    value: V,
    expires_at: Instant,
}

/// 通用内存缓存
///
/// 使用 `Arc<Mutex<HashMap>>` 实现线程安全的 KV 缓存。
/// 适用于缓存分类列表、标签列表、仪表盘统计等低频变更数据。
///
/// 用法：
/// ```rust
/// let cache = AppCache::<Vec<Category>>::new(Duration::from_secs(300));
/// // 读取（命中则返回缓存，未命中返回 None）
/// if let Some(cats) = cache.get("all_categories") { ... }
/// // 写入
/// cache.set("all_categories", categories, None);
/// // 失效
/// cache.invalidate("all_categories");
/// ```
#[derive(Clone)]
pub struct AppCache<V: Clone> {
    store: Arc<Mutex<HashMap<String, CacheEntry<V>>>>,
    default_ttl: Duration,
}

impl<V: Clone> AppCache<V> {
    /// 创建缓存实例
    ///
    /// # 参数
    /// - `default_ttl` — 默认缓存有效期
    pub fn new(default_ttl: Duration) -> Self {
        Self {
            store: Arc::new(Mutex::new(HashMap::new())),
            default_ttl,
        }
    }

    /// 获取缓存值
    ///
    /// 如果缓存存在且未过期，返回 `Some(value)`；否则返回 `None` 并清除过期条目。
    pub fn get(&self, key: &str) -> Option<V> {
        let mut store = self.store.lock().unwrap();
        if let Some(entry) = store.get(key) {
            if Instant::now() < entry.expires_at {
                return Some(entry.value.clone());
            }
            // 过期，移除
            store.remove(key);
        }
        None
    }

    /// 写入缓存
    ///
    /// # 参数
    /// - `key` — 缓存键
    /// - `value` — 缓存值
    /// - `ttl` — 可选的自定义 TTL，为 None 时使用默认 TTL
    pub fn set(&self, key: &str, value: V, ttl: Option<Duration>) {
        let mut store = self.store.lock().unwrap();
        let ttl = ttl.unwrap_or(self.default_ttl);
        store.insert(
            key.to_string(),
            CacheEntry {
                value,
                expires_at: Instant::now() + ttl,
            },
        );
    }

    /// 使指定缓存失效
    pub fn invalidate(&self, key: &str) {
        let mut store = self.store.lock().unwrap();
        store.remove(key);
    }

    /// 使所有以指定前缀开头的缓存失效
    ///
    /// 用于批量清除相关缓存，如写操作后清除所有文章列表缓存。
    pub fn invalidate_prefix(&self, prefix: &str) {
        let mut store = self.store.lock().unwrap();
        store.retain(|k, _| !k.starts_with(prefix));
    }

    /// 清除所有缓存
    pub fn clear(&self) {
        let mut store = self.store.lock().unwrap();
        store.clear();
    }

    /// 清除所有过期条目（可定期调用，防止内存泄漏）
    pub fn cleanup_expired(&self) {
        let mut store = self.store.lock().unwrap();
        let now = Instant::now();
        store.retain(|_, entry| now < entry.expires_at);
    }
}
