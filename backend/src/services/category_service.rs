//! 分类服务模块
//!
//! 提供文章分类的 CRUD 操作。分类的 slug 由名称自动生成。
//! 每篇文章可以属于一个分类（多对一关系）。
//!
//! 性能优化：
//! - 列表查询支持缓存（通过 AppCache 注入）
//! - 写操作后自动失效缓存

use diesel::prelude::*;
use diesel::OptionalExtension;
use slug::slugify;

use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::category::*;
use crate::schema::categories;
use crate::utils::cache::AppCache;

/// 缓存键常量
const CACHE_KEY_ALL: &str = "categories:all";

/// 获取所有分类（按名称字母序排列）
///
/// 优先从缓存读取，缓存未命中时查询数据库并写入缓存。
pub fn list_categories_cached(pool: &DbPool, cache: &AppCache<Vec<Category>>) -> AppResult<Vec<Category>> {
    // 缓存命中
    if let Some(cached) = cache.get(CACHE_KEY_ALL) {
        return Ok(cached);
    }

    // 缓存未命中，查询数据库
    let cats = list_categories(pool)?;
    cache.set(CACHE_KEY_ALL, cats.clone(), None);
    Ok(cats)
}

/// 获取所有分类（按名称字母序排列）— 无缓存版本
pub fn list_categories(pool: &DbPool) -> AppResult<Vec<Category>> {
    let mut conn = pool.get()?;
    let cats = categories::table
        .order(categories::name.asc())
        .load::<Category>(&mut conn)?;
    Ok(cats)
}

/// 通过 ID 获取单个分类
pub fn get_category(pool: &DbPool, cat_id: i32) -> AppResult<Category> {
    let mut conn = pool.get()?;
    let cat = categories::table.find(cat_id).first::<Category>(&mut conn)?;
    Ok(cat)
}

/// 创建新分类
///
/// slug 由名称自动生成（如 "技术" → "ji-shu"）。
/// 如果分类名已存在，返回 409 Conflict 并提示用户。
/// 创建后自动失效分类列表缓存。
pub fn create_category(pool: &DbPool, name: &str, description: Option<String>, cache: Option<&AppCache<Vec<Category>>>) -> AppResult<Category> {
    let mut conn = pool.get()?;

    // 先检查分类名是否已存在
    let existing = categories::table
        .filter(categories::name.eq(name))
        .first::<Category>(&mut conn)
        .optional()?;
    if existing.is_some() {
        return Err(crate::errors::AppError::conflict(
            crate::errors::error_codes::CATEGORY_ALREADY_EXISTS,
            format!("分类「{}」已存在", name),
        ));
    }

    let new_slug = slugify(name);

    // 检查 slug 是否冲突
    let slug_exists = categories::table
        .filter(categories::slug.eq(&new_slug))
        .first::<Category>(&mut conn)
        .optional()?;
    if slug_exists.is_some() {
        return Err(crate::errors::AppError::conflict(
            crate::errors::error_codes::CATEGORY_ALREADY_EXISTS,
            format!("分类别名「{}」已被占用，请使用不同的名称", new_slug),
        ));
    }

    let new_cat = NewCategory {
        name: name.to_string(),
        slug: new_slug,
        description,
    };
    let cat = diesel::insert_into(categories::table)
        .values(&new_cat)
        .get_result::<Category>(&mut conn)?;

    // 写操作后失效缓存
    if let Some(cache) = cache {
        cache.invalidate(CACHE_KEY_ALL);
    }

    Ok(cat)
}

/// 更新分类（部分更新）
///
/// 使用 Diesel 的 AsChangeset，只更新请求中提供的字段。
/// 更新后自动失效分类列表缓存。
pub fn update_category(pool: &DbPool, cat_id: i32, req: &UpdateCategory, cache: Option<&AppCache<Vec<Category>>>) -> AppResult<Category> {
    let mut conn = pool.get()?;
    diesel::update(categories::table.find(cat_id))
        .set(req)
        .execute(&mut conn)?;

    if let Some(cache) = cache {
        cache.invalidate(CACHE_KEY_ALL);
    }

    get_category(pool, cat_id)
}

/// 删除分类
///
/// 注意：如果有文章引用该分类（posts.category_id），删除会失败（外键约束）。
/// 应先将相关文章的分类设为 NULL 或其他分类。
/// 删除后自动失效分类列表缓存。
pub fn delete_category(pool: &DbPool, cat_id: i32, cache: Option<&AppCache<Vec<Category>>>) -> AppResult<()> {
    let mut conn = pool.get()?;
    diesel::delete(categories::table.find(cat_id)).execute(&mut conn)?;

    if let Some(cache) = cache {
        cache.invalidate(CACHE_KEY_ALL);
    }

    Ok(())
}
