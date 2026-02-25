//! 站点配置数据模型模块
//!
//! 使用 Key-Value 模式存储站点配置，支持动态扩展。
//! 配置项通过管理后台批量更新。

use chrono::NaiveDateTime;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::schema::site_configs;

/// 站点配置数据库模型（对应 site_configs 表）
#[derive(Debug, Queryable, Selectable, Serialize, Identifiable)]
#[diesel(table_name = site_configs)]
pub struct SiteConfig {
    pub id: i32,
    /// 配置键（唯一），如 "site_name"、"allow_registration"
    pub key: String,
    /// 配置值（字符串，可存储 JSON）
    pub value: String,
    pub updated_at: NaiveDateTime,
}

/// 新配置项插入模型
#[derive(Debug, Insertable)]
#[diesel(table_name = site_configs)]
pub struct NewSiteConfig {
    pub key: String,
    pub value: String,
}

/// 批量更新站点配置请求 DTO
#[derive(Debug, Deserialize)]
pub struct UpdateSiteConfigRequest {
    pub configs: Vec<ConfigItem>,
}

/// 单个配置项（用于批量更新）
#[derive(Debug, Deserialize, Serialize)]
pub struct ConfigItem {
    pub key: String,
    pub value: String,
}
