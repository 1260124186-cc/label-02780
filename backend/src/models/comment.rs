//! 评论数据模型模块
//!
//! 定义评论相关的数据结构。评论支持单层嵌套回复（通过 parent_id）。
//! 评论默认状态为 "pending"，需管理员审核后才对外可见。

use chrono::NaiveDateTime;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::post::Post;
use crate::models::user::{User, UserResponse};
use crate::schema::comments;

/// 评论数据库模型（对应 comments 表）
#[derive(Debug, Queryable, Selectable, Serialize, Identifiable, Associations)]
#[diesel(table_name = comments)]
#[diesel(belongs_to(Post))]
#[diesel(belongs_to(User))]
pub struct Comment {
    pub id: i32,
    pub content: String,
    pub post_id: i32,
    pub user_id: i32,
    /// 父评论 ID，用于回复功能（单层嵌套）
    pub parent_id: Option<i32>,
    /// 评论状态："pending"（待审核）/ "approved"（已通过）/ "rejected"（已拒绝）
    pub status: String,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

/// 新评论插入模型（status 由数据库默认值 "pending" 设置）
#[derive(Debug, Insertable)]
#[diesel(table_name = comments)]
pub struct NewComment {
    pub content: String,
    pub post_id: i32,
    pub user_id: i32,
    pub parent_id: Option<i32>,
}

/// 创建评论请求 DTO
#[derive(Debug, Deserialize)]
pub struct CreateCommentRequest {
    /// 评论内容（会通过 ammonia::clean() 清理 HTML）
    pub content: String,
    /// 回复的父评论 ID（可选）
    pub parent_id: Option<i32>,
}

/// 评论响应 DTO（包含评论者信息）
#[derive(Debug, Serialize)]
pub struct CommentResponse {
    pub id: i32,
    pub content: String,
    /// 评论者信息（不含密码）
    pub user: UserResponse,
    pub parent_id: Option<i32>,
    pub status: String,
    pub created_at: NaiveDateTime,
}
