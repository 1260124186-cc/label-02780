use bcrypt::{hash, verify, DEFAULT_COST};
use diesel::prelude::*;
use serde::Serialize;

use crate::config::Config;
use crate::db::DbPool;
use crate::errors::{AppError, AppResult};
use crate::middleware::auth::create_token;
use crate::models::user::*;
use crate::schema::users;

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: UserResponse,
}

pub fn register(
    pool: &DbPool,
    req: &RegisterRequest,
) -> AppResult<UserResponse> {
    let mut conn = pool.get()?;

    // Check if username exists
    let existing = users::table
        .filter(users::username.eq(&req.username))
        .or_filter(users::email.eq(&req.email))
        .first::<User>(&mut conn)
        .optional()
        .map_err(|e| AppError::InternalError(e.to_string()))?;

    if existing.is_some() {
        return Err(AppError::Conflict("用户名或邮箱已存在".to_string()));
    }

    let password_hash = hash(&req.password, DEFAULT_COST)?;
    let new_user = NewUser::new(req.username.clone(), req.email.clone(), password_hash);

    let user = diesel::insert_into(users::table)
        .values(&new_user)
        .get_result::<User>(&mut conn)?;

    Ok(UserResponse::from(user))
}

pub fn login(
    pool: &DbPool,
    req: &LoginRequest,
    config: &Config,
) -> AppResult<AuthResponse> {
    let mut conn = pool.get()?;

    let user = users::table
        .filter(
            users::username
                .eq(&req.username_or_email)
                .or(users::email.eq(&req.username_or_email)),
        )
        .first::<User>(&mut conn)
        .optional()
        .map_err(|e| AppError::InternalError(e.to_string()))?
        .ok_or_else(|| AppError::Unauthorized("用户名或密码错误".to_string()))?;

    if !user.is_active {
        return Err(AppError::Forbidden("账号已被禁用".to_string()));
    }

    if !verify(&req.password, &user.password_hash)? {
        return Err(AppError::Unauthorized("用户名或密码错误".to_string()));
    }

    let expiration = if req.remember_me.unwrap_or(false) {
        config.jwt_remember_me_days * 24
    } else {
        config.jwt_expiration_hours
    };

    let token = create_token(user.id, &user.username, &user.role, &config.jwt_secret, expiration)?;

    Ok(AuthResponse {
        token,
        user: UserResponse::from(user),
    })
}

pub fn get_current_user(pool: &DbPool, user_id: i32) -> AppResult<UserResponse> {
    let mut conn = pool.get()?;
    let user = users::table
        .find(user_id)
        .first::<User>(&mut conn)?;
    Ok(UserResponse::from(user))
}
