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

pub fn create_post(pool: &DbPool, user_id: i32, req: &CreatePostRequest) -> AppResult<PostResponse> {
    let mut conn = pool.get()?;

    let html_content = markdown_to_html(&req.content);
    let excerpt = generate_excerpt(&req.content, 200);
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

    // Handle tags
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

    // If status is published, set published_at
    if post.status == "published" {
        diesel::update(posts::table.find(post.id))
            .set(posts::published_at.eq(Some(Utc::now().naive_utc())))
            .execute(&mut conn)?;
    }

    get_post_by_id(pool, post.id)
}

pub fn update_post(
    pool: &DbPool,
    post_id: i32,
    req: &UpdatePostRequest,
) -> AppResult<PostResponse> {
    let mut conn = pool.get()?;

    let mut update = UpdatePost {
        title: None,
        slug: None,
        content: None,
        html_content: None,
        excerpt: None,
        cover_image: req.cover_image.clone(),
        category_id: req.category_id.map(Some),
        status: req.status.clone(),
        published_at: None,
        updated_at: Utc::now().naive_utc(),
    };

    if let Some(ref title) = req.title {
        update.title = Some(title.clone());
        update.slug = Some(slugify(title));
    }

    if let Some(ref content) = req.content {
        update.html_content = Some(markdown_to_html(content));
        update.excerpt = Some(generate_excerpt(content, 200));
        update.content = Some(content.clone());
    }

    if let Some(ref status) = req.status {
        if status == "published" {
            // Check if already published
            let existing = posts::table.find(post_id).first::<Post>(&mut conn)?;
            if existing.published_at.is_none() {
                update.published_at = Some(Some(Utc::now().naive_utc()));
            }
        }
    }

    diesel::update(posts::table.find(post_id))
        .set(&update)
        .execute(&mut conn)?;

    // Update tags if provided
    if let Some(ref tag_ids) = req.tag_ids {
        diesel::delete(post_tags::table.filter(post_tags::post_id.eq(post_id)))
            .execute(&mut conn)?;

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

pub fn delete_post(pool: &DbPool, post_id: i32) -> AppResult<()> {
    let mut conn = pool.get()?;
    diesel::delete(posts::table.find(post_id)).execute(&mut conn)?;
    Ok(())
}

pub fn get_post_by_id(pool: &DbPool, post_id: i32) -> AppResult<PostResponse> {
    let mut conn = pool.get()?;

    let post = posts::table.find(post_id).first::<Post>(&mut conn)?;
    let author = users::table.find(post.author_id).first::<User>(&mut conn)?;

    let category = if let Some(cat_id) = post.category_id {
        categories::table.find(cat_id).first::<Category>(&mut conn).ok()
    } else {
        None
    };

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

pub fn get_post_by_slug(pool: &DbPool, post_slug: &str) -> AppResult<PostResponse> {
    let mut conn = pool.get()?;

    let post = posts::table
        .filter(posts::slug.eq(post_slug))
        .first::<Post>(&mut conn)?;

    // Increment view count
    diesel::update(posts::table.find(post.id))
        .set(posts::view_count.eq(post.view_count + 1))
        .execute(&mut conn)?;

    get_post_by_id(pool, post.id)
}

pub fn list_posts(pool: &DbPool, query: &PostQuery) -> AppResult<PostListResponse> {
    let mut conn = pool.get()?;
    let page = query.page.unwrap_or(1);
    let per_page = query.per_page.unwrap_or(10);
    let offset = (page - 1) * per_page;

    // Declare search_pattern BEFORE boxed queries so it outlives them
    let search_pattern = query.search.as_ref().map(|s| format!("%{}%", s));

    let mut count_query = posts::table.into_boxed();
    let mut data_query = posts::table.into_boxed();

    if let Some(ref status) = query.status {
        count_query = count_query.filter(posts::status.eq(status));
        data_query = data_query.filter(posts::status.eq(status));
    }

    if let Some(category_id) = query.category_id {
        count_query = count_query.filter(posts::category_id.eq(category_id));
        data_query = data_query.filter(posts::category_id.eq(category_id));
    }

    if let Some(author_id) = query.author_id {
        count_query = count_query.filter(posts::author_id.eq(author_id));
        data_query = data_query.filter(posts::author_id.eq(author_id));
    }

    if let Some(ref pattern) = search_pattern {
        count_query = count_query.filter(
            posts::title.ilike(pattern).or(posts::content.ilike(pattern)),
        );
        data_query = data_query.filter(
            posts::title.ilike(pattern).or(posts::content.ilike(pattern)),
        );
    }

    let total: i64 = count_query.count().get_result(&mut conn)?;

    let post_list = data_query
        .order(posts::created_at.desc())
        .offset(offset)
        .limit(per_page)
        .load::<Post>(&mut conn)?;

    // Handle tag filter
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

    let mut items = Vec::new();
    for post in post_list {
        let author = users::table
            .find(post.author_id)
            .first::<User>(&mut conn)?;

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

    let total_pages = (total as f64 / per_page as f64).ceil() as i64;

    Ok(PostListResponse {
        posts: items,
        total,
        page,
        per_page,
        total_pages,
    })
}
