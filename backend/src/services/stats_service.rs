use diesel::prelude::*;
use serde::Serialize;

use crate::db::DbPool;
use crate::errors::AppResult;
use crate::schema::{comments, posts, users};

#[derive(Debug, Serialize)]
pub struct DashboardStats {
    pub total_users: i64,
    pub total_posts: i64,
    pub total_published_posts: i64,
    pub total_comments: i64,
    pub pending_comments: i64,
    pub total_views: i64,
    pub recent_posts: Vec<RecentPost>,
}

#[derive(Debug, Serialize)]
pub struct RecentPost {
    pub id: i32,
    pub title: String,
    pub status: String,
    pub view_count: i32,
    pub created_at: chrono::NaiveDateTime,
}

pub fn get_dashboard_stats(pool: &DbPool) -> AppResult<DashboardStats> {
    let mut conn = pool.get()?;

    let total_users: i64 = users::table.count().get_result(&mut conn)?;
    let total_posts: i64 = posts::table.count().get_result(&mut conn)?;
    let total_published_posts: i64 = posts::table
        .filter(posts::status.eq("published"))
        .count()
        .get_result(&mut conn)?;
    let total_comments: i64 = comments::table.count().get_result(&mut conn)?;
    let pending_comments: i64 = comments::table
        .filter(comments::status.eq("pending"))
        .count()
        .get_result(&mut conn)?;

    let total_views: i64 = posts::table
        .select(diesel::dsl::sum(posts::view_count))
        .first::<Option<i64>>(&mut conn)?
        .unwrap_or(0);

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
        total_users,
        total_posts,
        total_published_posts,
        total_comments,
        pending_comments,
        total_views,
        recent_posts,
    })
}
