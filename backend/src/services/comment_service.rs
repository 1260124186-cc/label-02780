use diesel::prelude::*;

use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::comment::*;
use crate::models::user::{User, UserResponse};
use crate::schema::{comments, users};

pub fn list_comments_for_post(pool: &DbPool, post_id: i32, include_pending: bool, current_user_id: Option<i32>) -> AppResult<Vec<CommentResponse>> {
    let mut conn = pool.get()?;

    let comment_list = if include_pending {
        comments::table
            .filter(comments::post_id.eq(post_id))
            .order(comments::created_at.asc())
            .load::<Comment>(&mut conn)?
    } else if let Some(uid) = current_user_id {
        // 显示已审核的 + 当前用户自己的待审核评论
        comments::table
            .filter(comments::post_id.eq(post_id))
            .filter(
                comments::status.eq("approved")
                    .or(comments::user_id.eq(uid))
            )
            .order(comments::created_at.asc())
            .load::<Comment>(&mut conn)?
    } else {
        comments::table
            .filter(comments::post_id.eq(post_id))
            .filter(comments::status.eq("approved"))
            .order(comments::created_at.asc())
            .load::<Comment>(&mut conn)?
    };

    let mut responses = Vec::new();
    for comment in comment_list {
        let user = users::table
            .find(comment.user_id)
            .first::<User>(&mut conn)?;
        responses.push(CommentResponse {
            id: comment.id,
            content: comment.content,
            user: UserResponse::from(user),
            parent_id: comment.parent_id,
            status: comment.status,
            created_at: comment.created_at,
        });
    }

    Ok(responses)
}

pub fn create_comment(
    pool: &DbPool,
    post_id: i32,
    user_id: i32,
    req: &CreateCommentRequest,
) -> AppResult<CommentResponse> {
    let mut conn = pool.get()?;

    let sanitized_content = ammonia::clean(&req.content);

    let new_comment = NewComment {
        content: sanitized_content,
        post_id,
        user_id,
        parent_id: req.parent_id,
    };

    // 评论默认为 pending 状态，需要管理员审核
    let comment = diesel::insert_into(comments::table)
        .values(&new_comment)
        .get_result::<Comment>(&mut conn)?;

    let user = users::table
        .find(comment.user_id)
        .first::<User>(&mut conn)?;

    Ok(CommentResponse {
        id: comment.id,
        content: comment.content,
        user: UserResponse::from(user),
        parent_id: comment.parent_id,
        status: comment.status,
        created_at: comment.created_at,
    })
}

pub fn approve_comment(pool: &DbPool, comment_id: i32) -> AppResult<()> {
    let mut conn = pool.get()?;
    diesel::update(comments::table.find(comment_id))
        .set(comments::status.eq("approved"))
        .execute(&mut conn)?;
    Ok(())
}

pub fn reject_comment(pool: &DbPool, comment_id: i32) -> AppResult<()> {
    let mut conn = pool.get()?;
    diesel::update(comments::table.find(comment_id))
        .set(comments::status.eq("rejected"))
        .execute(&mut conn)?;
    Ok(())
}

pub fn delete_comment(pool: &DbPool, comment_id: i32) -> AppResult<()> {
    let mut conn = pool.get()?;
    diesel::delete(comments::table.find(comment_id)).execute(&mut conn)?;
    Ok(())
}

pub fn list_all_comments(pool: &DbPool, page: i64, per_page: i64) -> AppResult<(Vec<CommentResponse>, i64)> {
    let mut conn = pool.get()?;
    let offset = (page - 1) * per_page;

    let total: i64 = comments::table.count().get_result(&mut conn)?;

    let comment_list = comments::table
        .order(comments::created_at.desc())
        .offset(offset)
        .limit(per_page)
        .load::<Comment>(&mut conn)?;

    let mut responses = Vec::new();
    for comment in comment_list {
        let user = users::table
            .find(comment.user_id)
            .first::<User>(&mut conn)?;
        responses.push(CommentResponse {
            id: comment.id,
            content: comment.content,
            user: UserResponse::from(user),
            parent_id: comment.parent_id,
            status: comment.status,
            created_at: comment.created_at,
        });
    }

    Ok((responses, total))
}
