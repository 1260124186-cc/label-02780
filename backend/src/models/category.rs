//! 分类数据模型模块
//!
//! 定义文章分类的数据结构。每篇文章可以属于一个分类（多对一关系）。

use chrono::NaiveDateTime;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::schema::categories;

/// 分类数据库模型（对应 categories 表）
#[derive(Debug, Queryable, Selectable, Serialize, Identifiable, Clone)]
#[diesel(table_name = categories)]
pub struct Category {
    pub id: i32,
    pub name: String,
    /// URL 友好的别名，由名称自动生成
    pub slug: String,
    pub description: Option<String>,
    pub created_at: NaiveDateTime,
}

/// 新分类插入模型
#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = categories)]
pub struct NewCategory {
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
}

/// 分类部分更新模型（所有字段可选）
#[derive(Debug, AsChangeset, Deserialize)]
#[diesel(table_name = categories)]
pub struct UpdateCategory {
    pub name: Option<String>,
    pub slug: Option<String>,
    pub description: Option<String>,
}
