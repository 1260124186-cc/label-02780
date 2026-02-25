//! 抽象 trait 模块
//!
//! 定义系统核心的 trait 抽象，实现关注点分离：
//! - `Repository` — 数据访问层抽象（可替换为不同数据库实现或 Mock）
//! - `EventBus` — 事件发布/订阅抽象（解耦业务模块间的依赖）
//! - `ApiResponse` — 统一 API 响应格式
//! - `Paginated` — 通用分页抽象

pub mod repository;
pub mod event_bus;
pub mod response;
