//! 标签数据模型模块
//!
//! 定义标签和文章-标签关联表的数据结构。
//! 标签与文章通过 post_tags 关联表实现多对多关系。

use chrono::NaiveDateTime;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::post::Post;
use crate::schema::{post_tags, tags};

/// 标签数据库模型（对应 tags 表）
#[derive(Debug, Queryable, Selectable, Serialize, Identifiable, Clone)]
#[diesel(table_name = tags)]
pub struct Tag {
    pub id: i32,
    pub name: String,
    /// URL 友好的别名，由名称自动生成
    pub slug: String,
    pub created_at: NaiveDateTime,
}

/// 新标签插入模型
#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = tags)]
pub struct NewTag {
    pub name: String,
    pub slug: String,
}

/// 文章-标签关联表模型（多对多关系）
///
/// 联合主键：(post_id, tag_id)
/// 外键 ON DELETE CASCADE：删除文章或标签时自动清理关联记录。
#[derive(Debug, Queryable, Insertable, Associations, Identifiable, Selectable)]
#[diesel(table_name = post_tags)]
#[diesel(belongs_to(Post))]
#[diesel(belongs_to(Tag))]
#[diesel(primary_key(post_id, tag_id))]
pub struct PostTag {
    pub post_id: i32,
    pub tag_id: i32,
}
