use chrono::NaiveDateTime;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::post::Post;
use crate::models::user::{User, UserResponse};
use crate::schema::comments;

#[derive(Debug, Queryable, Selectable, Serialize, Identifiable, Associations)]
#[diesel(table_name = comments)]
#[diesel(belongs_to(Post))]
#[diesel(belongs_to(User))]
pub struct Comment {
    pub id: i32,
    pub content: String,
    pub post_id: i32,
    pub user_id: i32,
    pub parent_id: Option<i32>,
    pub status: String,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = comments)]
pub struct NewComment {
    pub content: String,
    pub post_id: i32,
    pub user_id: i32,
    pub parent_id: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct CreateCommentRequest {
    pub content: String,
    pub parent_id: Option<i32>,
}

#[derive(Debug, Serialize)]
pub struct CommentResponse {
    pub id: i32,
    pub content: String,
    pub user: UserResponse,
    pub parent_id: Option<i32>,
    pub status: String,
    pub created_at: NaiveDateTime,
}
