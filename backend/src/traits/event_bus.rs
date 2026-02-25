//! 事件总线（Event Bus）模块
//!
//! 提供发布/订阅模式的事件系统，解耦业务模块间的依赖。
//!
//! 使用场景：
//! - 文章发布后自动清除缓存、发送通知
//! - 用户注册后发送欢迎邮件、初始化默认设置
//! - 评论审核后通知文章作者
//!
//! 设计特点：
//! - 同步事件处理（适合当前单进程架构）
//! - 类型安全的事件定义
//! - 支持多个处理器订阅同一事件
//! - 处理器错误不影响主流程（仅记录日志）

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// 系统事件枚举
///
/// 定义所有可能的业务事件。新增功能模块只需添加新的事件变体，
/// 无需修改已有代码（开闭原则）。
#[derive(Debug, Clone)]
pub enum AppEvent {
    // --- 用户事件 ---
    /// 用户注册成功
    UserRegistered { user_id: i32, username: String },
    /// 用户登录成功
    UserLoggedIn { user_id: i32, ip: String },
    /// 用户账号被禁用
    UserDisabled { user_id: i32 },

    // --- 文章事件 ---
    /// 文章创建（含草稿）
    PostCreated { post_id: i32, author_id: i32 },
    /// 文章发布（状态变为 published）
    PostPublished { post_id: i32, author_id: i32 },
    /// 文章更新
    PostUpdated { post_id: i32 },
    /// 文章删除
    PostDeleted { post_id: i32 },

    // --- 评论事件 ---
    /// 新评论创建
    CommentCreated { comment_id: i32, post_id: i32, user_id: i32 },
    /// 评论审核通过
    CommentApproved { comment_id: i32, post_id: i32 },
    /// 评论被拒绝
    CommentRejected { comment_id: i32 },

    // --- 分类/标签事件 ---
    /// 分类变更（创建/更新/删除）
    CategoryChanged,
    /// 标签变更（创建/删除）
    TagChanged,

    // --- 系统事件 ---
    /// 缓存需要失效
    CacheInvalidate { prefix: String },
}

/// 事件处理器类型
///
/// 接收事件引用，返回 `()`。
/// 处理器内部的错误应自行处理（记录日志），不应向上传播。
pub type EventHandler = Arc<dyn Fn(&AppEvent) + Send + Sync>;

/// 事件总线
///
/// 管理事件处理器的注册和事件的分发。
/// 通过 `Arc<Mutex<>>` 实现线程安全。
///
/// 用法：
/// ```rust
/// let bus = EventBus::new();
///
/// // 注册处理器
/// bus.subscribe("cache_invalidator", Arc::new(|event| {
///     match event {
///         AppEvent::PostPublished { .. } => { /* 清除文章列表缓存 */ }
///         _ => {}
///     }
/// }));
///
/// // 发布事件
/// bus.publish(AppEvent::PostPublished { post_id: 1, author_id: 1 });
/// ```
#[derive(Clone)]
pub struct EventBus {
    handlers: Arc<Mutex<HashMap<String, EventHandler>>>,
}

impl EventBus {
    /// 创建空的事件总线
    pub fn new() -> Self {
        Self {
            handlers: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// 注册事件处理器
    ///
    /// # 参数
    /// - `name` — 处理器名称（用于日志和去重）
    /// - `handler` — 处理器函数
    pub fn subscribe(&self, name: &str, handler: EventHandler) {
        let mut handlers = self.handlers.lock().unwrap();
        handlers.insert(name.to_string(), handler);
        tracing::debug!(handler = name, "事件处理器已注册");
    }

    /// 取消注册事件处理器
    pub fn unsubscribe(&self, name: &str) {
        let mut handlers = self.handlers.lock().unwrap();
        handlers.remove(name);
        tracing::debug!(handler = name, "事件处理器已移除");
    }

    /// 发布事件
    ///
    /// 同步调用所有已注册的处理器。
    /// 单个处理器 panic 不会影响其他处理器的执行。
    pub fn publish(&self, event: AppEvent) {
        let handlers = self.handlers.lock().unwrap();
        let event_name = format!("{:?}", event);

        tracing::debug!(
            event = %event_name,
            handler_count = handlers.len(),
            "发布事件"
        );

        for (name, handler) in handlers.iter() {
            // 使用 catch_unwind 防止单个处理器 panic 影响其他处理器
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                handler(&event);
            }));

            if let Err(e) = result {
                tracing::error!(
                    handler = %name,
                    event = %event_name,
                    error = ?e,
                    "事件处理器执行失败"
                );
            }
        }
    }

    /// 获取已注册的处理器数量
    pub fn handler_count(&self) -> usize {
        self.handlers.lock().unwrap().len()
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}

/// 注册默认的事件处理器
///
/// 在应用启动时调用，注册系统内置的事件处理器。
/// 第三方扩展可以通过 `event_bus.subscribe()` 添加自定义处理器。
pub fn register_default_handlers(event_bus: &EventBus) {
    // 日志处理器：记录所有事件
    event_bus.subscribe(
        "audit_logger",
        Arc::new(|event| {
            match event {
                AppEvent::UserRegistered { user_id, username } => {
                    tracing::info!(user_id, username = %username, "新用户注册");
                }
                AppEvent::UserLoggedIn { user_id, ip } => {
                    tracing::info!(user_id, ip = %ip, "用户登录");
                }
                AppEvent::PostPublished { post_id, author_id } => {
                    tracing::info!(post_id, author_id, "文章发布");
                }
                AppEvent::CommentCreated { comment_id, post_id, user_id } => {
                    tracing::info!(comment_id, post_id, user_id, "新评论");
                }
                _ => {
                    tracing::debug!(event = ?event, "事件触发");
                }
            }
        }),
    );
}
