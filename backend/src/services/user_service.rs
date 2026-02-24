use chrono::Utc;
use diesel::prelude::*;

use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::user::*;
use crate::schema::users;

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

pub fn get_user(pool: &DbPool, user_id: i32) -> AppResult<UserResponse> {
    let mut conn = pool.get()?;
    let user = users::table
        .find(user_id)
        .first::<User>(&mut conn)?;
    Ok(UserResponse::from(user))
}

pub fn update_user(pool: &DbPool, user_id: i32, req: &AdminUpdateUserRequest) -> AppResult<UserResponse> {
    let mut conn = pool.get()?;

    let update = UpdateUser {
        username: req.username.clone(),
        email: req.email.clone(),
        role: req.role.clone(),
        avatar: None,
        bio: None,
        is_active: req.is_active,
        updated_at: Utc::now().naive_utc(),
    };

    diesel::update(users::table.find(user_id))
        .set(&update)
        .execute(&mut conn)?;

    get_user(pool, user_id)
}

pub fn toggle_user_active(pool: &DbPool, user_id: i32) -> AppResult<UserResponse> {
    let mut conn = pool.get()?;

    let user = users::table
        .find(user_id)
        .first::<User>(&mut conn)?;

    diesel::update(users::table.find(user_id))
        .set((
            users::is_active.eq(!user.is_active),
            users::updated_at.eq(Utc::now().naive_utc()),
        ))
        .execute(&mut conn)?;

    get_user(pool, user_id)
}

pub fn update_profile(pool: &DbPool, user_id: i32, req: &UpdateProfileRequest) -> AppResult<UserResponse> {
    let mut conn = pool.get()?;

    let update = UpdateUser {
        username: req.username.clone(),
        email: None,
        role: None,
        avatar: req.avatar.clone(),
        bio: req.bio.clone(),
        is_active: None,
        updated_at: Utc::now().naive_utc(),
    };

    diesel::update(users::table.find(user_id))
        .set(&update)
        .execute(&mut conn)?;

    get_user(pool, user_id)
}
