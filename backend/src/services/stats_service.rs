//! 统计服务模块
//!
//! 为管理后台仪表盘提供聚合统计数据，包括用户数、文章数、评论数、
//! 浏览量和最近发布的文章列表。
//!
//! 性能优化：
//! - 使用 SQL 子查询合并多个 COUNT 为单次查询
//! - 支持缓存（通过外部 AppCache 实现）

use diesel::prelude::*;
use diesel::sql_types::{BigInt, Nullable};
use serde::Serialize;

use crate::db::DbPool;
use crate::errors::AppResult;
use crate::schema::{posts};

/// 仪表盘统计数据
#[derive(Debug, Serialize, Clone)]
pub struct DashboardStats {
    /// 注册用户总数
    pub total_users: i64,
    /// 文章总数（含草稿）
    pub total_posts: i64,
    /// 已发布文章数
    pub total_published_posts: i64,
    /// 评论总数（含待审核）
    pub total_comments: i64,
    /// 待审核评论数
    pub pending_comments: i64,
    /// 所有文章的总浏览量
    pub total_views: i64,
    /// 最近创建的 5 篇文章
    pub recent_posts: Vec<RecentPost>,
}

/// 最近文章摘要信息（用于仪表盘展示）
#[derive(Debug, Serialize, Clone)]
pub struct RecentPost {
    pub id: i32,
    pub title: String,
    pub status: String,
    pub view_count: i32,
    pub created_at: chrono::NaiveDateTime,
}

/// 聚合统计结果（对应 SQL 子查询返回的行）
#[derive(QueryableByName, Debug)]
struct AggregateStats {
    #[diesel(sql_type = BigInt)]
    total_users: i64,
    #[diesel(sql_type = BigInt)]
    total_posts: i64,
    #[diesel(sql_type = BigInt)]
    total_published_posts: i64,
    #[diesel(sql_type = BigInt)]
    total_comments: i64,
    #[diesel(sql_type = BigInt)]
    pending_comments: i64,
    #[diesel(sql_type = Nullable<BigInt>)]
    total_views: Option<i64>,
}

/// 获取仪表盘统计数据
///
/// 优化后仅执行 2 次数据库查询（原来 7 次）：
/// 1. 一次 SQL 子查询获取所有聚合统计
/// 2. 一次 SELECT 获取最近 5 篇文章
///
/// # 性能说明
/// 对于中小规模博客（万级数据量）性能足够。
/// 大规模场景建议在调用层添加 AppCache 缓存（TTL 5 分钟）。
pub fn get_dashboard_stats(pool: &DbPool) -> AppResult<DashboardStats> {
    let mut conn = pool.get()?;

    // 单次 SQL 查询获取所有聚合统计（6 个子查询合并为 1 次网络往返）
    let stats = diesel::sql_query(
        "SELECT \
            (SELECT COUNT(*) FROM users) AS total_users, \
            (SELECT COUNT(*) FROM posts) AS total_posts, \
            (SELECT COUNT(*) FROM posts WHERE status = 'published') AS total_published_posts, \
            (SELECT COUNT(*) FROM comments) AS total_comments, \
            (SELECT COUNT(*) FROM comments WHERE status = 'pending') AS pending_comments, \
            (SELECT SUM(view_count) FROM posts) AS total_views"
    )
    .get_result::<AggregateStats>(&mut conn)?;

    // 获取最近 5 篇文章（按创建时间倒序）
    let recent_posts = posts::table
        .select((posts::id, posts::title, posts::status, posts::view_count, posts::created_at))
        .order(posts::created_at.desc())
        .limit(5)
        .load::<(i32, String, String, i32, chrono::NaiveDateTime)>(&mut conn)?
        .into_iter()
        .map(|(id, title, status, view_count, created_at)| RecentPost {
            id,
            title,
            status,
            view_count,
            created_at,
        })
        .collect();

    Ok(DashboardStats {
        total_users: stats.total_users,
        total_posts: stats.total_posts,
        total_published_posts: stats.total_published_posts,
        total_comments: stats.total_comments,
        pending_comments: stats.pending_comments,
        total_views: stats.total_views.unwrap_or(0),
        recent_posts,
    })
}
