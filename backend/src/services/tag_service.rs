//! 标签服务模块
//!
//! 提供标签的 CRUD 操作。标签的 slug 由名称自动生成。
//! 标签与文章通过 post_tags 关联表实现多对多关系。
//!
//! 性能优化：
//! - 列表查询支持缓存（通过 AppCache 注入）
//! - 写操作后自动失效缓存

use diesel::prelude::*;
use slug::slugify;

use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::tag::*;
use crate::schema::tags;
use crate::utils::cache::AppCache;

/// 缓存键常量
const CACHE_KEY_ALL: &str = "tags:all";

/// 获取所有标签（按名称字母序排列）— 带缓存
pub fn list_tags_cached(pool: &DbPool, cache: &AppCache<Vec<Tag>>) -> AppResult<Vec<Tag>> {
    if let Some(cached) = cache.get(CACHE_KEY_ALL) {
        return Ok(cached);
    }

    let tag_list = list_tags(pool)?;
    cache.set(CACHE_KEY_ALL, tag_list.clone(), None);
    Ok(tag_list)
}

/// 获取所有标签（按名称字母序排列）— 无缓存版本
pub fn list_tags(pool: &DbPool) -> AppResult<Vec<Tag>> {
    let mut conn = pool.get()?;
    let tag_list = tags::table
        .order(tags::name.asc())
        .load::<Tag>(&mut conn)?;
    Ok(tag_list)
}

/// 通过 ID 获取单个标签
pub fn get_tag(pool: &DbPool, tag_id: i32) -> AppResult<Tag> {
    let mut conn = pool.get()?;
    let tag = tags::table.find(tag_id).first::<Tag>(&mut conn)?;
    Ok(tag)
}

/// 创建新标签
///
/// slug 由名称自动生成（如 "Rust" → "rust"，"C++" → "c"）。
/// 如果标签名已存在，数据库唯一约束会返回 409 Conflict。
/// 创建后自动失效标签列表缓存。
pub fn create_tag(pool: &DbPool, name: &str, cache: Option<&AppCache<Vec<Tag>>>) -> AppResult<Tag> {
    let mut conn = pool.get()?;
    let new_tag = NewTag {
        name: name.to_string(),
        slug: slugify(name),
    };
    let tag = diesel::insert_into(tags::table)
        .values(&new_tag)
        .get_result::<Tag>(&mut conn)?;

    if let Some(cache) = cache {
        cache.invalidate(CACHE_KEY_ALL);
    }

    Ok(tag)
}

/// 删除标签
///
/// 关联的 post_tags 记录会通过数据库外键 ON DELETE CASCADE 自动删除。
/// 删除后自动失效标签列表缓存。
pub fn delete_tag(pool: &DbPool, tag_id: i32, cache: Option<&AppCache<Vec<Tag>>>) -> AppResult<()> {
    let mut conn = pool.get()?;
    diesel::delete(tags::table.find(tag_id)).execute(&mut conn)?;

    if let Some(cache) = cache {
        cache.invalidate(CACHE_KEY_ALL);
    }

    Ok(())
}
