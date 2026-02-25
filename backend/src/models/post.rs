//! 文章数据模型模块
//!
//! 定义文章相关的所有数据结构：数据库映射、请求/响应 DTO、查询参数。
//! 文章同时存储 Markdown 原文（content）和渲染后的 HTML（html_content），
//! 编辑时使用原文，展示时直接使用 HTML，避免每次请求都渲染。

use chrono::NaiveDateTime;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::category::Category;
use crate::models::tag::Tag;
use crate::models::user::{User, UserResponse};
use crate::schema::posts;

/// 文章数据库模型（对应 posts 表）
#[derive(Debug, Queryable, Selectable, Serialize, Identifiable, Associations)]
#[diesel(table_name = posts)]
#[diesel(belongs_to(User, foreign_key = author_id))]
#[diesel(belongs_to(Category, foreign_key = category_id))]
pub struct Post {
    pub id: i32,
    pub title: String,
    /// URL 友好的别名，由标题自动生成（如 "hello-world"）
    pub slug: String,
    /// Markdown 原文（用于编辑）
    pub content: String,
    /// 渲染后的安全 HTML（用于展示，已通过 ammonia 清理）
    pub html_content: String,
    /// 自动生成的纯文本摘要（最多 200 字符）
    pub excerpt: Option<String>,
    pub cover_image: Option<String>,
    pub author_id: i32,
    pub category_id: Option<i32>,
    /// 文章状态："draft"（草稿）或 "published"（已发布）
    pub status: String,
    pub view_count: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    /// 首次发布时间（仅在状态变为 published 时设置，后续编辑不更新）
    pub published_at: Option<NaiveDateTime>,
}

/// 新文章插入模型
#[derive(Debug, Insertable)]
#[diesel(table_name = posts)]
pub struct NewPost {
    pub title: String,
    pub slug: String,
    pub content: String,
    pub html_content: String,
    pub excerpt: Option<String>,
    pub cover_image: Option<String>,
    pub author_id: i32,
    pub category_id: Option<i32>,
    pub status: String,
}

/// 文章部分更新模型（AsChangeset）
///
/// 所有字段均为 Option，`None` 的字段不会被更新。
/// `category_id` 使用 `Option<Option<i32>>` 双层嵌套：
/// - `None` → 不更新
/// - `Some(Some(id))` → 设置为指定分类
/// - `Some(None)` → 清除分类（设为 NULL）
#[derive(Debug, AsChangeset)]
#[diesel(table_name = posts)]
pub struct UpdatePost {
    pub title: Option<String>,
    pub slug: Option<String>,
    pub content: Option<String>,
    pub html_content: Option<String>,
    pub excerpt: Option<String>,
    pub cover_image: Option<String>,
    pub category_id: Option<Option<i32>>,
    pub status: Option<String>,
    pub published_at: Option<Option<NaiveDateTime>>,
    pub updated_at: NaiveDateTime,
}

/// 创建文章请求 DTO
#[derive(Debug, Deserialize)]
pub struct CreatePostRequest {
    pub title: String,
    /// Markdown 格式内容
    pub content: String,
    pub category_id: Option<i32>,
    /// 关联的标签 ID 列表
    pub tag_ids: Option<Vec<i32>>,
    /// 默认 "draft"，可设为 "published" 直接发布
    pub status: Option<String>,
    pub cover_image: Option<String>,
}

/// 更新文章请求 DTO（所有字段可选，部分更新）
#[derive(Debug, Deserialize)]
pub struct UpdatePostRequest {
    pub title: Option<String>,
    pub content: Option<String>,
    pub category_id: Option<i32>,
    pub tag_ids: Option<Vec<i32>>,
    pub status: Option<String>,
    pub cover_image: Option<String>,
}

/// 文章详情响应 DTO（包含关联的作者、分类、标签信息）
#[derive(Debug, Serialize)]
pub struct PostResponse {
    pub id: i32,
    pub title: String,
    pub slug: String,
    pub content: String,
    pub html_content: String,
    pub excerpt: Option<String>,
    pub cover_image: Option<String>,
    pub author: UserResponse,
    pub category: Option<Category>,
    pub tags: Vec<Tag>,
    pub status: String,
    pub view_count: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    pub published_at: Option<NaiveDateTime>,
}

/// 文章列表项 DTO（不含 content 和 html_content，减少传输量）
#[derive(Debug, Serialize)]
pub struct PostListItem {
    pub id: i32,
    pub title: String,
    pub slug: String,
    pub excerpt: Option<String>,
    pub cover_image: Option<String>,
    pub author: UserResponse,
    pub category: Option<Category>,
    pub tags: Vec<Tag>,
    pub status: String,
    pub view_count: i32,
    pub created_at: NaiveDateTime,
    pub published_at: Option<NaiveDateTime>,
}

/// 分页文章列表响应
#[derive(Debug, Serialize)]
pub struct PostListResponse {
    pub posts: Vec<PostListItem>,
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
    pub total_pages: i64,
}

/// 文章查询参数（支持分页 + 多维筛选）
#[derive(Debug, Deserialize)]
pub struct PostQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    /// 按状态筛选："published" / "draft"
    pub status: Option<String>,
    /// 按分类 ID 筛选
    pub category_id: Option<i32>,
    /// 按标签 ID 筛选
    pub tag_id: Option<i32>,
    /// 模糊搜索标题和内容（ILIKE）
    pub search: Option<String>,
    /// 按作者 ID 筛选
    pub author_id: Option<i32>,
}
