//! 文章服务模块
//!
//! 处理文章的创建、更新、删除、查询等核心业务逻辑。
//! 包含 Markdown 渲染、摘要生成、Slug 生成、标签关联管理等功能。

use chrono::Utc;
use diesel::prelude::*;
use slug::slugify;

use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::category::Category;
use crate::models::post::*;
use crate::models::tag::{PostTag, Tag};
use crate::models::user::{User, UserResponse};
use crate::schema::{categories, post_tags, posts, tags, users};
use crate::utils::markdown::{generate_excerpt, markdown_to_html};

/// 创建新文章
///
/// 处理流程：
/// 1. 将 Markdown 内容渲染为安全的 HTML（通过 ammonia 清理 XSS）
/// 2. 从 Markdown 内容自动生成摘要（最多 200 字符，在单词边界截断）
/// 3. 从标题自动生成 URL slug（如 "Hello World" → "hello-world"）
/// 4. 插入文章记录到数据库
/// 5. 如果提供了 tag_ids，批量插入文章-标签关联记录
/// 6. 如果状态为 "published"，自动设置 published_at 时间戳
///
/// # 参数
/// - `user_id` — 当前登录用户 ID，作为文章作者
/// - `req` — 创建请求，包含标题、内容、分类、标签等
pub fn create_post(pool: &DbPool, user_id: i32, req: &CreatePostRequest) -> AppResult<PostResponse> {
    let mut conn = pool.get()?;

    // Markdown → HTML，同时通过 ammonia::clean() 清理潜在的 XSS 攻击代码
    let html_content = markdown_to_html(&req.content);
    // 从 Markdown 原文生成纯文本摘要，过滤标题行和代码块标记
    let excerpt = generate_excerpt(&req.content, 200);
    // 从标题生成 URL 友好的 slug，如 "Rust 入门" → "rust-ru-men"
    let post_slug = slugify(&req.title);
    let status = req.status.clone().unwrap_or_else(|| "draft".to_string());

    let new_post = NewPost {
        title: req.title.clone(),
        slug: post_slug,
        content: req.content.clone(),
        html_content,
        excerpt: Some(excerpt),
        cover_image: req.cover_image.clone(),
        author_id: user_id,
        category_id: req.category_id,
        status,
    };

    let post = diesel::insert_into(posts::table)
        .values(&new_post)
        .get_result::<Post>(&mut conn)?;

    // 批量插入文章-标签关联记录（多对多关系）
    if let Some(ref tag_ids) = req.tag_ids {
        let post_tags: Vec<PostTag> = tag_ids
            .iter()
            .map(|tag_id| PostTag {
                post_id: post.id,
                tag_id: *tag_id,
            })
            .collect();
        diesel::insert_into(post_tags::table)
            .values(&post_tags)
            .execute(&mut conn)?;
    }

    // 如果直接发布，设置发布时间为当前时间
    if post.status == "published" {
        diesel::update(posts::table.find(post.id))
            .set(posts::published_at.eq(Some(Utc::now().naive_utc())))
            .execute(&mut conn)?;
    }

    // 重新查询完整的文章信息（包含关联的作者、分类、标签）
    get_post_by_id(pool, post.id)
}

/// 更新文章（部分更新）
///
/// 使用 Diesel 的 AsChangeset 机制，只更新请求中提供的字段（非 None 字段）。
///
/// 特殊处理逻辑：
/// - 更新标题时：自动重新生成 slug
/// - 更新内容时：自动重新渲染 HTML 和摘要
/// - 状态变为 "published" 且之前未发布：自动设置 published_at
/// - 提供 tag_ids 时：先删除旧的关联，再插入新的（全量替换策略）
pub fn update_post(
    pool: &DbPool,
    post_id: i32,
    req: &UpdatePostRequest,
) -> AppResult<PostResponse> {
    let mut conn = pool.get()?;

    // 构建部分更新结构体，None 字段不会被更新
    let mut update = UpdatePost {
        title: None,
        slug: None,
        content: None,
        html_content: None,
        excerpt: None,
        cover_image: req.cover_image.clone(),
        // Option<i32> → Option<Option<i32>>：外层 Some 表示要更新，内层值为新的 category_id
        category_id: req.category_id.map(Some),
        status: req.status.clone(),
        published_at: None,
        updated_at: Utc::now().naive_utc(),
    };

    // 标题变更时同步更新 slug
    if let Some(ref title) = req.title {
        update.title = Some(title.clone());
        update.slug = Some(slugify(title));
    }

    // 内容变更时重新渲染 HTML 和摘要
    if let Some(ref content) = req.content {
        update.html_content = Some(markdown_to_html(content));
        update.excerpt = Some(generate_excerpt(content, 200));
        update.content = Some(content.clone());
    }

    // 状态变为 published 时，仅在首次发布时设置 published_at
    // 避免重复编辑已发布文章时覆盖原始发布时间
    if let Some(ref status) = req.status {
        if status == "published" {
            let existing = posts::table.find(post_id).first::<Post>(&mut conn)?;
            if existing.published_at.is_none() {
                update.published_at = Some(Some(Utc::now().naive_utc()));
            }
        }
    }

    diesel::update(posts::table.find(post_id))
        .set(&update)
        .execute(&mut conn)?;

    // 标签关联更新：全量替换策略（先删后插）
    // 只在请求中明确提供了 tag_ids 时才更新，未提供则保持不变
    if let Some(ref tag_ids) = req.tag_ids {
        // 删除该文章的所有旧标签关联
        diesel::delete(post_tags::table.filter(post_tags::post_id.eq(post_id)))
            .execute(&mut conn)?;

        // 插入新的标签关联
        let new_post_tags: Vec<PostTag> = tag_ids
            .iter()
            .map(|tag_id| PostTag {
                post_id,
                tag_id: *tag_id,
            })
            .collect();

        if !new_post_tags.is_empty() {
            diesel::insert_into(post_tags::table)
                .values(&new_post_tags)
                .execute(&mut conn)?;
        }
    }

    get_post_by_id(pool, post_id)
}

/// 删除文章
///
/// 直接删除文章记录。关联的 post_tags 记录会通过数据库外键 ON DELETE CASCADE 自动删除。
/// 关联的评论也会通过 ON DELETE CASCADE 自动删除。
pub fn delete_post(pool: &DbPool, post_id: i32) -> AppResult<()> {
    let mut conn = pool.get()?;
    diesel::delete(posts::table.find(post_id)).execute(&mut conn)?;
    Ok(())
}

/// 通过 ID 获取文章详情
///
/// 执行多次关联查询，组装完整的文章响应：
/// 1. 查询文章基本信息
/// 2. 查询作者信息（users 表）
/// 3. 查询分类信息（categories 表，可选）
/// 4. 通过 post_tags 关联表查询标签列表
pub fn get_post_by_id(pool: &DbPool, post_id: i32) -> AppResult<PostResponse> {
    let mut conn = pool.get()?;

    let post = posts::table.find(post_id).first::<Post>(&mut conn)?;
    let author = users::table.find(post.author_id).first::<User>(&mut conn)?;

    // 分类是可选的（category_id 可为 NULL），查询失败时返回 None
    let category = if let Some(cat_id) = post.category_id {
        categories::table.find(cat_id).first::<Category>(&mut conn).ok()
    } else {
        None
    };

    // 通过关联表查询文章的所有标签
    // 步骤：post_tags → 获取 tag_id 列表 → tags 表批量查询
    let tag_ids: Vec<i32> = post_tags::table
        .filter(post_tags::post_id.eq(post_id))
        .select(post_tags::tag_id)
        .load(&mut conn)?;

    let post_tags_list = if !tag_ids.is_empty() {
        tags::table
            .filter(tags::id.eq_any(&tag_ids))
            .load::<Tag>(&mut conn)?
    } else {
        vec![]
    };

    Ok(PostResponse {
        id: post.id,
        title: post.title,
        slug: post.slug,
        content: post.content,
        html_content: post.html_content,
        excerpt: post.excerpt,
        cover_image: post.cover_image,
        author: UserResponse::from(author),
        category,
        tags: post_tags_list,
        status: post.status,
        view_count: post.view_count,
        created_at: post.created_at,
        updated_at: post.updated_at,
        published_at: post.published_at,
    })
}

/// 通过 slug 获取文章详情（前台访问）
///
/// 与 `get_post_by_id` 的区别：
/// - 使用 slug 而非 ID 查询（SEO 友好的 URL）
/// - 自动递增浏览量（view_count + 1）
/// - 直接组装响应，避免 get_post_by_id 的重复查询
pub fn get_post_by_slug(pool: &DbPool, post_slug: &str) -> AppResult<PostResponse> {
    let mut conn = pool.get()?;

    let post = posts::table
        .filter(posts::slug.eq(post_slug))
        .first::<Post>(&mut conn)?;

    // 原子递增浏览量
    diesel::update(posts::table.find(post.id))
        .set(posts::view_count.eq(post.view_count + 1))
        .execute(&mut conn)?;

    // 直接组装响应，避免再调用 get_post_by_id 产生重复查询
    let author = users::table.find(post.author_id).first::<User>(&mut conn)?;

    let category = if let Some(cat_id) = post.category_id {
        categories::table.find(cat_id).first::<Category>(&mut conn).ok()
    } else {
        None
    };

    let tag_ids: Vec<i32> = post_tags::table
        .filter(post_tags::post_id.eq(post.id))
        .select(post_tags::tag_id)
        .load(&mut conn)?;

    let post_tags_list = if !tag_ids.is_empty() {
        tags::table
            .filter(tags::id.eq_any(&tag_ids))
            .load::<Tag>(&mut conn)?
    } else {
        vec![]
    };

    Ok(PostResponse {
        id: post.id,
        title: post.title,
        slug: post.slug,
        content: post.content,
        html_content: post.html_content,
        excerpt: post.excerpt,
        cover_image: post.cover_image,
        author: UserResponse::from(author),
        category,
        tags: post_tags_list,
        status: post.status,
        view_count: post.view_count + 1, // 反映递增后的值
        created_at: post.created_at,
        updated_at: post.updated_at,
        published_at: post.published_at,
    })
}

/// 分页查询文章列表（支持多维筛选）
///
/// 筛选维度：
/// - `status` — 文章状态（published/draft）
/// - `category_id` — 按分类筛选
/// - `author_id` — 按作者筛选
/// - `search` — 标题和内容模糊搜索（ILIKE，不区分大小写）
/// - `tag_id` — 按标签筛选（内存过滤，因为 Diesel boxed query 不支持 JOIN 动态组合）
///
/// 实现细节：
/// - 使用 `into_boxed()` 动态构建查询条件，避免泛型爆炸
/// - count_query 和 data_query 分别用于统计总数和获取分页数据
/// - search_pattern 在 boxed query 之前声明，确保生命周期足够长
/// - 标签筛选在数据库查询后通过内存过滤实现（trade-off：简化查询 vs 性能）
pub fn list_posts(pool: &DbPool, query: &PostQuery) -> AppResult<PostListResponse> {
    let mut conn = pool.get()?;
    let page = query.page.unwrap_or(1);
    let per_page = query.per_page.unwrap_or(10);
    let offset = (page - 1) * per_page;

    // search_pattern 必须在 boxed query 之前声明，
    // 因为 boxed query 会借用它的引用，需要确保生命周期
    let search_pattern = query.search.as_ref().map(|s| format!("%{}%", s));

    // 使用 into_boxed() 将查询转为 trait object，支持动态添加 WHERE 条件
    // 需要两个独立的 boxed query：一个用于 COUNT，一个用于 SELECT
    let mut count_query = posts::table.into_boxed();
    let mut data_query = posts::table.into_boxed();

    // 按状态筛选
    if let Some(ref status) = query.status {
        count_query = count_query.filter(posts::status.eq(status));
        data_query = data_query.filter(posts::status.eq(status));
    }

    // 按分类筛选
    if let Some(category_id) = query.category_id {
        count_query = count_query.filter(posts::category_id.eq(category_id));
        data_query = data_query.filter(posts::category_id.eq(category_id));
    }

    // 按作者筛选
    if let Some(author_id) = query.author_id {
        count_query = count_query.filter(posts::author_id.eq(author_id));
        data_query = data_query.filter(posts::author_id.eq(author_id));
    }

    // 模糊搜索：同时匹配标题和内容（ILIKE 不区分大小写）
    if let Some(ref pattern) = search_pattern {
        count_query = count_query.filter(
            posts::title.ilike(pattern).or(posts::content.ilike(pattern)),
        );
        data_query = data_query.filter(
            posts::title.ilike(pattern).or(posts::content.ilike(pattern)),
        );
    }

    // 先获取总数（用于分页计算）
    let total: i64 = count_query.count().get_result(&mut conn)?;

    // 获取当前页数据，按创建时间倒序排列
    let post_list = data_query
        .order(posts::created_at.desc())
        .offset(offset)
        .limit(per_page)
        .load::<Post>(&mut conn)?;

    // 标签筛选：通过内存过滤实现
    // 原因：Diesel 的 boxed query 不支持动态 JOIN，
    // 而标签筛选需要 JOIN post_tags 表，因此在查询后过滤
    let post_list = if let Some(tag_id) = query.tag_id {
        let post_ids: Vec<i32> = post_tags::table
            .filter(post_tags::tag_id.eq(tag_id))
            .select(post_tags::post_id)
            .load(&mut conn)?;
        post_list
            .into_iter()
            .filter(|p| post_ids.contains(&p.id))
            .collect()
    } else {
        post_list
    };

    // ===== 批量查询关联数据，消除 N+1 问题 =====

    // 1. 收集所有需要查询的 ID
    let author_ids: Vec<i32> = post_list.iter().map(|p| p.author_id).collect();
    let category_ids: Vec<i32> = post_list.iter().filter_map(|p| p.category_id).collect();
    let post_ids: Vec<i32> = post_list.iter().map(|p| p.id).collect();

    // 2. 批量查询所有作者（1 次查询替代 N 次）
    let authors: Vec<User> = if !author_ids.is_empty() {
        users::table
            .filter(users::id.eq_any(&author_ids))
            .load::<User>(&mut conn)?
    } else {
        vec![]
    };
    let author_map: std::collections::HashMap<i32, User> =
        authors.into_iter().map(|u| (u.id, u)).collect();

    // 3. 批量查询所有分类（1 次查询替代 N 次）
    let cats: Vec<Category> = if !category_ids.is_empty() {
        categories::table
            .filter(categories::id.eq_any(&category_ids))
            .load::<Category>(&mut conn)?
    } else {
        vec![]
    };
    let category_map: std::collections::HashMap<i32, Category> =
        cats.into_iter().map(|c| (c.id, c)).collect();

    // 4. 批量查询所有文章-标签关联（1 次查询替代 N 次）
    let all_post_tag_relations: Vec<(i32, i32)> = if !post_ids.is_empty() {
        post_tags::table
            .filter(post_tags::post_id.eq_any(&post_ids))
            .select((post_tags::post_id, post_tags::tag_id))
            .load::<(i32, i32)>(&mut conn)?
    } else {
        vec![]
    };

    // 5. 收集所有 tag_id 并批量查询标签（1 次查询）
    let all_tag_ids: Vec<i32> = all_post_tag_relations.iter().map(|(_, tid)| *tid).collect();
    let all_tags: Vec<Tag> = if !all_tag_ids.is_empty() {
        tags::table
            .filter(tags::id.eq_any(&all_tag_ids))
            .load::<Tag>(&mut conn)?
    } else {
        vec![]
    };
    let tag_map: std::collections::HashMap<i32, Tag> =
        all_tags.into_iter().map(|t| (t.id, t)).collect();

    // 6. 构建 post_id -> Vec<Tag> 的映射
    let mut post_tags_map: std::collections::HashMap<i32, Vec<Tag>> = std::collections::HashMap::new();
    for (pid, tid) in &all_post_tag_relations {
        if let Some(tag) = tag_map.get(tid) {
            post_tags_map.entry(*pid).or_default().push(tag.clone());
        }
    }

    // 7. 组装响应（纯内存操作，无数据库查询）
    let mut items = Vec::new();
    for post in post_list {
        let author = author_map
            .get(&post.author_id)
            .cloned()
            .expect("author must exist");

        let category = post.category_id.and_then(|cid| category_map.get(&cid).cloned());
        let post_tags_list = post_tags_map.remove(&post.id).unwrap_or_default();

        // PostListItem 不包含 content 和 html_content，减少传输量
        items.push(PostListItem {
            id: post.id,
            title: post.title,
            slug: post.slug,
            excerpt: post.excerpt,
            cover_image: post.cover_image,
            author: UserResponse::from(author),
            category,
            tags: post_tags_list,
            status: post.status,
            view_count: post.view_count,
            created_at: post.created_at,
            published_at: post.published_at,
        });
    }

    // 计算总页数（向上取整）
    let total_pages = (total as f64 / per_page as f64).ceil() as i64;

    Ok(PostListResponse {
        posts: items,
        total,
        page,
        per_page,
        total_pages,
    })
}
