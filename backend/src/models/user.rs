//! 用户数据模型模块
//!
//! 定义用户相关的所有数据结构：数据库映射、请求 DTO、响应 DTO。
//! `UserResponse` 通过 `From<User>` 转换，确保 `password_hash` 永远不会泄露到 API 响应。

use chrono::NaiveDateTime;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::schema::users;

/// 用户数据库模型（对应 users 表）
///
/// 包含 password_hash，仅在 Service 层内部使用，不应直接返回给客户端。
#[derive(Debug, Clone, Queryable, Selectable, Serialize, Identifiable)]
#[diesel(table_name = users)]
pub struct User {
    pub id: i32,
    pub username: String,
    pub email: String,
    pub password_hash: String, // 仅内部使用，不暴露给 API
    pub role: String,          // "user" 或 "admin"
    pub avatar: Option<String>,
    pub bio: Option<String>,
    pub is_active: bool,       // false 时用户无法登录
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

/// 新用户插入模型
#[derive(Debug, Insertable)]
#[diesel(table_name = users)]
pub struct NewUser {
    pub username: String,
    pub email: String,
    pub password_hash: String,
    pub role: String,
}

impl NewUser {
    /// 创建新用户，默认角色为 "user"
    pub fn new(username: String, email: String, password_hash: String) -> Self {
        NewUser {
            username,
            email,
            password_hash,
            role: "user".to_string(),
        }
    }
}

/// 用户部分更新模型（AsChangeset）
///
/// 所有字段均为 Option，`None` 的字段不会被更新。
/// 这是 Diesel 的 AsChangeset 机制：只更新有值的字段。
#[derive(Debug, AsChangeset)]
#[diesel(table_name = users)]
pub struct UpdateUser {
    pub username: Option<String>,
    pub email: Option<String>,
    pub role: Option<String>,
    pub avatar: Option<String>,
    pub bio: Option<String>,
    pub is_active: Option<bool>,
    pub updated_at: NaiveDateTime, // 每次更新都设置为当前时间
}

/// 用户 API 响应 DTO（不含 password_hash）
///
/// 通过 `From<User>` 自动转换，确保密码哈希永远不会泄露。
#[derive(Debug, Serialize, Clone)]
pub struct UserResponse {
    pub id: i32,
    pub username: String,
    pub email: String,
    pub role: String,
    pub avatar: Option<String>,
    pub bio: Option<String>,
    pub is_active: bool,
    pub created_at: NaiveDateTime,
    // 注意：不包含 password_hash 和 updated_at
}

/// User → UserResponse 转换（消费所有权）
impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        UserResponse {
            id: user.id,
            username: user.username,
            email: user.email,
            role: user.role,
            avatar: user.avatar,
            bio: user.bio,
            is_active: user.is_active,
            created_at: user.created_at,
        }
    }
}

/// User → UserResponse 转换（借用引用）
impl From<&User> for UserResponse {
    fn from(user: &User) -> Self {
        UserResponse {
            id: user.id,
            username: user.username.clone(),
            email: user.email.clone(),
            role: user.role.clone(),
            avatar: user.avatar.clone(),
            bio: user.bio.clone(),
            is_active: user.is_active,
            created_at: user.created_at,
        }
    }
}

/// 登录请求 DTO
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    /// 支持用户名或邮箱登录
    pub username_or_email: String,
    pub password: String,
    /// 记住我：true 时 Token 有效期延长至 7 天
    pub remember_me: Option<bool>,
}

/// 注册请求 DTO（带声明式验证）
///
/// 使用 validator crate 的 `#[validate]` 属性定义验证规则，
/// 在 Handler 中通过 `body.validate()` 触发验证。
#[derive(Debug, Deserialize, Validate)]
pub struct RegisterRequest {
    #[validate(length(min = 3, max = 50, message = "用户名需要3-50个字符"))]
    pub username: String,
    #[validate(email(message = "邮箱格式不正确"))]
    pub email: String,
    #[validate(length(min = 6, message = "密码至少需要6个字符"))]
    pub password: String,
}

/// 用户更新个人资料请求 DTO（所有字段可选）
#[derive(Debug, Deserialize)]
pub struct UpdateProfileRequest {
    pub username: Option<String>,
    pub avatar: Option<String>,
    pub bio: Option<String>,
}

/// 管理员更新用户请求 DTO（所有字段可选）
#[derive(Debug, Deserialize)]
pub struct AdminUpdateUserRequest {
    pub username: Option<String>,
    pub email: Option<String>,
    pub role: Option<String>,
    pub is_active: Option<bool>,
}
