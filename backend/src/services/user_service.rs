//! 用户管理服务模块
//!
//! 提供用户列表查询、用户信息更新、账号启用/禁用、个人资料编辑等功能。
//! 管理员操作和普通用户操作分开处理，确保权限隔离。

use chrono::Utc;
use diesel::prelude::*;

use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::user::*;
use crate::schema::users;

/// 分页获取用户列表（管理员接口）
///
/// 按创建时间倒序排列，返回用户列表和总数。
/// 通过 `UserResponse::from()` 转换，确保密码哈希不会泄露。
pub fn list_users(pool: &DbPool, page: i64, per_page: i64) -> AppResult<(Vec<UserResponse>, i64)> {
    let mut conn = pool.get()?;
    let offset = (page - 1) * per_page;

    let total: i64 = users::table
        .count()
        .get_result(&mut conn)?;

    let user_list = users::table
        .order(users::created_at.desc())
        .offset(offset)
        .limit(per_page)
        .load::<User>(&mut conn)?;

    let responses: Vec<UserResponse> = user_list.into_iter().map(UserResponse::from).collect();
    Ok((responses, total))
}

/// 获取指定用户详情（管理员接口）
pub fn get_user(pool: &DbPool, user_id: i32) -> AppResult<UserResponse> {
    let mut conn = pool.get()?;
    let user = users::table
        .find(user_id)
        .first::<User>(&mut conn)?;
    Ok(UserResponse::from(user))
}

/// 管理员更新用户信息
///
/// 可更新字段：username、email、role、is_active。
/// 使用 Diesel 的 AsChangeset，`None` 字段不会被更新。
/// avatar 和 bio 在此接口中不可修改（由用户自己通过 update_profile 修改）。
pub fn update_user(pool: &DbPool, user_id: i32, req: &AdminUpdateUserRequest) -> AppResult<UserResponse> {
    let mut conn = pool.get()?;

    let update = UpdateUser {
        username: req.username.clone(),
        email: req.email.clone(),
        role: req.role.clone(),
        avatar: None,  // 管理员接口不修改头像
        bio: None,     // 管理员接口不修改简介
        is_active: req.is_active,
        updated_at: Utc::now().naive_utc(),
    };

    diesel::update(users::table.find(user_id))
        .set(&update)
        .execute(&mut conn)?;

    get_user(pool, user_id)
}

/// 切换用户启用/禁用状态（管理员接口）
///
/// 将 is_active 取反：启用 → 禁用，禁用 → 启用。
/// 被禁用的用户将无法登录（在 auth_service::login 中检查）。
pub fn toggle_user_active(pool: &DbPool, user_id: i32) -> AppResult<UserResponse> {
    let mut conn = pool.get()?;

    // 先查询当前状态
    let user = users::table
        .find(user_id)
        .first::<User>(&mut conn)?;

    // 取反 is_active 并更新
    diesel::update(users::table.find(user_id))
        .set((
            users::is_active.eq(!user.is_active),
            users::updated_at.eq(Utc::now().naive_utc()),
        ))
        .execute(&mut conn)?;

    get_user(pool, user_id)
}

/// 用户更新自己的个人资料
///
/// 可更新字段：username、avatar、bio。
/// 不可修改 email、role、is_active（这些由管理员控制）。
pub fn update_profile(pool: &DbPool, user_id: i32, req: &UpdateProfileRequest) -> AppResult<UserResponse> {
    let mut conn = pool.get()?;

    let update = UpdateUser {
        username: req.username.clone(),
        email: None,      // 用户不能自行修改邮箱
        role: None,       // 用户不能自行修改角色
        avatar: req.avatar.clone(),
        bio: req.bio.clone(),
        is_active: None,  // 用户不能自行修改启用状态
        updated_at: Utc::now().naive_utc(),
    };

    diesel::update(users::table.find(user_id))
        .set(&update)
        .execute(&mut conn)?;

    get_user(pool, user_id)
}
