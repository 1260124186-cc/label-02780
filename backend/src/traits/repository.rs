//! Repository trait 抽象层
//!
//! 定义数据访问层的通用接口，将业务逻辑与具体的数据库实现解耦。
//!
//! 设计原则：
//! - 每个领域实体对应一个 Repository trait
//! - trait 方法返回 `AppResult<T>`，统一错误处理
//! - 默认实现基于 Diesel + PostgreSQL，可替换为其他实现（如 Mock、SQLite、Redis）
//!
//! 用法示例：
//! ```rust
//! // 生产环境使用 PostgreSQL 实现
//! let repo = PgPostRepository::new(pool);
//!
//! // 测试环境使用 Mock 实现
//! let repo = MockPostRepository::new();
//!
//! // 业务逻辑只依赖 trait，不关心具体实现
//! fn list_posts(repo: &dyn PostRepository, query: &PostQuery) -> AppResult<PostListResponse> {
//!     repo.list(query)
//! }
//! ```

use crate::errors::AppResult;

/// 通用 CRUD Repository trait
///
/// 提供最基本的增删改查操作抽象。
/// 泛型参数：
/// - `Entity` — 数据库实体类型（如 `Post`、`User`）
/// - `CreateDto` — 创建请求 DTO
/// - `UpdateDto` — 更新请求 DTO
/// - `Id` — 主键类型（通常为 `i32`）
pub trait CrudRepository<Entity, CreateDto, UpdateDto, Id> {
    /// 通过 ID 查找单个实体
    fn find_by_id(&self, id: Id) -> AppResult<Entity>;

    /// 创建新实体
    fn create(&self, dto: &CreateDto) -> AppResult<Entity>;

    /// 更新实体
    fn update(&self, id: Id, dto: &UpdateDto) -> AppResult<Entity>;

    /// 删除实体
    fn delete(&self, id: Id) -> AppResult<()>;
}

/// 文章 Repository trait
///
/// 在通用 CRUD 基础上扩展文章特有的查询方法。
pub trait PostRepository {
    type Post;
    type PostListResponse;
    type PostQuery;
    type CreatePostRequest;
    type UpdatePostRequest;

    /// 分页查询文章列表（支持多维筛选）
    fn list(&self, query: &Self::PostQuery) -> AppResult<Self::PostListResponse>;

    /// 通过 slug 查询文章（前台访问，自增浏览量）
    fn find_by_slug(&self, slug: &str) -> AppResult<Self::Post>;

    /// 通过 ID 查询文章详情
    fn find_by_id(&self, id: i32) -> AppResult<Self::Post>;

    /// 创建文章
    fn create(&self, user_id: i32, req: &Self::CreatePostRequest) -> AppResult<Self::Post>;

    /// 更新文章
    fn update(&self, id: i32, req: &Self::UpdatePostRequest) -> AppResult<Self::Post>;

    /// 删除文章
    fn delete(&self, id: i32) -> AppResult<()>;
}

/// 用户 Repository trait
pub trait UserRepository {
    type User;
    type UserResponse;

    /// 通过 ID 查找用户
    fn find_by_id(&self, id: i32) -> AppResult<Self::User>;

    /// 通过用户名查找用户
    fn find_by_username(&self, username: &str) -> AppResult<Option<Self::User>>;

    /// 通过邮箱查找用户
    fn find_by_email(&self, email: &str) -> AppResult<Option<Self::User>>;

    /// 分页获取用户列表
    fn list(&self, page: i64, per_page: i64) -> AppResult<(Vec<Self::UserResponse>, i64)>;
}

/// 评论 Repository trait
pub trait CommentRepository {
    type Comment;
    type CommentResponse;
    type CreateCommentRequest;

    /// 获取文章的评论列表
    fn list_for_post(
        &self,
        post_id: i32,
        include_pending: bool,
        current_user_id: Option<i32>,
    ) -> AppResult<Vec<Self::CommentResponse>>;

    /// 创建评论
    fn create(
        &self,
        post_id: i32,
        user_id: i32,
        req: &Self::CreateCommentRequest,
    ) -> AppResult<Self::Comment>;

    /// 审核评论（通过/拒绝）
    fn update_status(&self, id: i32, status: &str) -> AppResult<Self::Comment>;

    /// 删除评论
    fn delete(&self, id: i32) -> AppResult<()>;
}

/// 分类 Repository trait
pub trait CategoryRepository {
    type Category;

    /// 获取所有分类
    fn list_all(&self) -> AppResult<Vec<Self::Category>>;

    /// 通过 ID 查找分类
    fn find_by_id(&self, id: i32) -> AppResult<Self::Category>;

    /// 创建分类
    fn create(&self, name: &str, description: Option<String>) -> AppResult<Self::Category>;

    /// 删除分类
    fn delete(&self, id: i32) -> AppResult<()>;
}

/// 标签 Repository trait
pub trait TagRepository {
    type Tag;

    /// 获取所有标签
    fn list_all(&self) -> AppResult<Vec<Self::Tag>>;

    /// 通过 ID 查找标签
    fn find_by_id(&self, id: i32) -> AppResult<Self::Tag>;

    /// 创建标签
    fn create(&self, name: &str) -> AppResult<Self::Tag>;

    /// 删除标签
    fn delete(&self, id: i32) -> AppResult<()>;
}
