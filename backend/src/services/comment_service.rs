//! 评论服务模块
//!
//! 处理评论的创建、审核、删除和查询。
//! 评论默认为 pending 状态，需管理员审核后才对外可见。
//! 所有用户输入通过 ammonia 清理 HTML，防止 XSS 攻击。

use diesel::prelude::*;

use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::comment::*;
use crate::models::user::{User, UserResponse};
use crate::schema::{comments, users};

/// 获取指定文章的评论列表
///
/// 根据调用者身份返回不同范围的评论：
/// - `include_pending=true`（管理员）：返回所有评论，包括待审核和已拒绝的
/// - `current_user_id=Some(uid)`（已登录用户）：返回已审核的 + 该用户自己的所有评论
///   （让用户能看到自己刚发的待审核评论，提升体验）
/// - 其他（未登录）：仅返回已审核的评论
///
/// 评论按创建时间升序排列（最早的在前），便于阅读对话流。
pub fn list_comments_for_post(pool: &DbPool, post_id: i32, include_pending: bool, current_user_id: Option<i32>) -> AppResult<Vec<CommentResponse>> {
    let mut conn = pool.get()?;

    // 根据权限级别构建不同的查询条件
    let comment_list = if include_pending {
        // 管理员模式：显示所有评论
        comments::table
            .filter(comments::post_id.eq(post_id))
            .order(comments::created_at.asc())
            .load::<Comment>(&mut conn)?
    } else if let Some(uid) = current_user_id {
        // 已登录用户：显示已审核的 + 自己的所有评论（包括 pending/rejected）
        // SQL: WHERE post_id = ? AND (status = 'approved' OR user_id = ?)
        comments::table
            .filter(comments::post_id.eq(post_id))
            .filter(
                comments::status.eq("approved")
                    .or(comments::user_id.eq(uid))
            )
            .order(comments::created_at.asc())
            .load::<Comment>(&mut conn)?
    } else {
        // 未登录用户：仅显示已审核的评论
        comments::table
            .filter(comments::post_id.eq(post_id))
            .filter(comments::status.eq("approved"))
            .order(comments::created_at.asc())
            .load::<Comment>(&mut conn)?
    };

    // ===== 批量查询用户信息，消除 N+1 问题 =====
    let user_ids: Vec<i32> = comment_list.iter().map(|c| c.user_id).collect();
    let user_list: Vec<User> = if !user_ids.is_empty() {
        users::table
            .filter(users::id.eq_any(&user_ids))
            .load::<User>(&mut conn)?
    } else {
        vec![]
    };
    let user_map: std::collections::HashMap<i32, User> =
        user_list.into_iter().map(|u| (u.id, u)).collect();

    // 组装响应 DTO（纯内存操作）
    let mut responses = Vec::new();
    for comment in comment_list {
        let user = user_map
            .get(&comment.user_id)
            .cloned()
            .expect("comment user must exist");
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

/// 创建新评论
///
/// 处理流程：
/// 1. 使用 ammonia::clean() 清理用户输入的 HTML 内容，防止 XSS
/// 2. 插入评论记录（默认 status = "pending"，由数据库默认值设置）
/// 3. 查询评论者信息，组装完整响应
///
/// # 安全
/// ammonia 会移除 `<script>` 标签、事件属性（onclick 等）、javascript: 协议链接，
/// 保留安全的 HTML 标签（`<p>`, `<strong>`, `<a>` 等）。
pub fn create_comment(
    pool: &DbPool,
    post_id: i32,
    user_id: i32,
    req: &CreateCommentRequest,
) -> AppResult<CommentResponse> {
    let mut conn = pool.get()?;

    // XSS 防护：清理用户输入中的危险 HTML
    let sanitized_content = ammonia::clean(&req.content);

    let new_comment = NewComment {
        content: sanitized_content,
        post_id,
        user_id,
        parent_id: req.parent_id, // 支持回复（单层嵌套）
    };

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

/// 审核通过评论（管理员操作）
///
/// 将评论状态从 "pending" 更新为 "approved"，使其对所有用户可见。
pub fn approve_comment(pool: &DbPool, comment_id: i32) -> AppResult<()> {
    let mut conn = pool.get()?;
    diesel::update(comments::table.find(comment_id))
        .set(comments::status.eq("approved"))
        .execute(&mut conn)?;
    Ok(())
}

/// 审核拒绝评论（管理员操作）
///
/// 将评论状态更新为 "rejected"，该评论将不再对普通用户可见。
pub fn reject_comment(pool: &DbPool, comment_id: i32) -> AppResult<()> {
    let mut conn = pool.get()?;
    diesel::update(comments::table.find(comment_id))
        .set(comments::status.eq("rejected"))
        .execute(&mut conn)?;
    Ok(())
}

/// 删除评论（管理员操作）
///
/// 物理删除评论记录。注意：如果有子评论（parent_id 指向该评论），
/// 子评论不会被级联删除（数据库未设置 ON DELETE CASCADE），
/// 子评论的 parent_id 会变成悬空引用。
pub fn delete_comment(pool: &DbPool, comment_id: i32) -> AppResult<()> {
    let mut conn = pool.get()?;
    diesel::delete(comments::table.find(comment_id)).execute(&mut conn)?;
    Ok(())
}

/// 管理员分页查看所有评论
///
/// 按创建时间倒序排列（最新的在前），返回评论列表和总数。
/// 用于管理后台的评论管理页面。
pub fn list_all_comments(pool: &DbPool, page: i64, per_page: i64) -> AppResult<(Vec<CommentResponse>, i64)> {
    let mut conn = pool.get()?;
    let offset = (page - 1) * per_page;

    // 先查总数，用于前端分页组件
    let total: i64 = comments::table.count().get_result(&mut conn)?;

    let comment_list = comments::table
        .order(comments::created_at.desc())
        .offset(offset)
        .limit(per_page)
        .load::<Comment>(&mut conn)?;

    // ===== 批量查询用户信息，消除 N+1 问题 =====
    let user_ids: Vec<i32> = comment_list.iter().map(|c| c.user_id).collect();
    let user_list: Vec<User> = if !user_ids.is_empty() {
        users::table
            .filter(users::id.eq_any(&user_ids))
            .load::<User>(&mut conn)?
    } else {
        vec![]
    };
    let user_map: std::collections::HashMap<i32, User> =
        user_list.into_iter().map(|u| (u.id, u)).collect();

    let mut responses = Vec::new();
    for comment in comment_list {
        let user = user_map
            .get(&comment.user_id)
            .cloned()
            .expect("comment user must exist");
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
