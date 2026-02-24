use chrono::NaiveDateTime;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::post::Post;
use crate::schema::{post_tags, tags};

#[derive(Debug, Queryable, Selectable, Serialize, Identifiable, Clone)]
#[diesel(table_name = tags)]
pub struct Tag {
    pub id: i32,
    pub name: String,
    pub slug: String,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = tags)]
pub struct NewTag {
    pub name: String,
    pub slug: String,
}

#[derive(Debug, Queryable, Insertable, Associations, Identifiable, Selectable)]
#[diesel(table_name = post_tags)]
#[diesel(belongs_to(Post))]
#[diesel(belongs_to(Tag))]
#[diesel(primary_key(post_id, tag_id))]
pub struct PostTag {
    pub post_id: i32,
    pub tag_id: i32,
}
