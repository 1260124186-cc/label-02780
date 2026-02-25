//! 认证服务模块
//!
//! 处理用户注册、登录和当前用户信息获取等核心认证业务逻辑。
//! 密码使用 bcrypt 算法加密存储，登录成功后签发 JWT Token。

use bcrypt::{hash, verify, DEFAULT_COST};
use diesel::prelude::*;
use serde::Serialize;

use crate::config::Config;
use crate::db::DbPool;
use crate::errors::{AppError, AppResult};
use crate::middleware::auth::create_token;
use crate::models::user::*;
use crate::schema::users;

/// 认证响应结构体，包含 JWT Token 和用户信息
#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: UserResponse,
}

/// 用户注册
///
/// 注册流程：
/// 1. 检查用户名和邮箱是否已被占用（唯一性校验）
/// 2. 使用 bcrypt 对密码进行哈希加密（DEFAULT_COST = 12）
/// 3. 创建新用户记录，默认角色为 "user"
///
/// # 错误
/// - `Conflict` — 用户名或邮箱已存在
/// - `InternalError` — 数据库操作或密码加密失败
pub fn register(
    pool: &DbPool,
    req: &RegisterRequest,
    config: &Config,
) -> AppResult<AuthResponse> {
    let mut conn = pool.get()?;

    // 同时检查用户名和邮箱是否已存在，避免两次查询
    let existing = users::table
        .filter(users::username.eq(&req.username))
        .or_filter(users::email.eq(&req.email))
        .first::<User>(&mut conn)
        .optional()
        .map_err(|e| AppError::db_error(format!("查询用户唯一性时失败: {}", e)))?;

    if let Some(existing_user) = existing {
        // 区分是用户名冲突还是邮箱冲突，提供更精确的错误信息
        if existing_user.username == req.username {
            return Err(AppError::user_already_exists("username")
                .with_details(format!("用户名 '{}' 已被注册", req.username)));
        } else {
            return Err(AppError::user_already_exists("email")
                .with_details(format!("邮箱 '{}' 已被注册", req.email)));
        }
    }

    // bcrypt 哈希密码，DEFAULT_COST = 12，平衡安全性和性能
    let password_hash = hash(&req.password, DEFAULT_COST)?;
    let new_user = NewUser::new(req.username.clone(), req.email.clone(), password_hash);

    let user = diesel::insert_into(users::table)
        .values(&new_user)
        .get_result::<User>(&mut conn)?;

    // 通过 From<User> 转换，自动排除 password_hash 字段
    let user_response = UserResponse::from(user);

    // 注册成功后自动签发 Token，实现注册即登录
    let token = create_token(
        user_response.id,
        &user_response.username,
        &user_response.role,
        &config.jwt_secret,
        config.jwt_expiration_hours,
    )?;

    Ok(AuthResponse {
        token,
        user: user_response,
    })
}

/// 用户登录
///
/// 登录流程：
/// 1. 通过用户名或邮箱查找用户（支持两种方式登录）
/// 2. 检查账号是否被禁用（is_active）
/// 3. 使用 bcrypt::verify 验证密码
/// 4. 根据 remember_me 选项计算 Token 有效期
/// 5. 签发 JWT Token（包含 user_id、username、role）
///
/// # Token 有效期
/// - 普通登录：`jwt_expiration_hours`（默认 24 小时）
/// - 记住我：`jwt_remember_me_days * 24`（默认 7 天）
///
/// # 错误
/// - `Unauthorized` — 用户不存在或密码错误（统一提示，防止用户枚举）
/// - `Forbidden` — 账号已被禁用
pub fn login(
    pool: &DbPool,
    req: &LoginRequest,
    config: &Config,
) -> AppResult<AuthResponse> {
    let mut conn = pool.get()?;

    // 支持用户名或邮箱登录：username = input OR email = input
    let user = users::table
        .filter(
            users::username
                .eq(&req.username_or_email)
                .or(users::email.eq(&req.username_or_email)),
        )
        .first::<User>(&mut conn)
        .optional()
        .map_err(|e| AppError::db_error(format!("查询登录用户时失败: {}", e)))?
        // 用户不存在时返回统一的错误信息，防止攻击者枚举有效用户名
        .ok_or_else(|| AppError::login_failed()
            .with_details(format!("未找到匹配 '{}' 的用户", req.username_or_email)))?;

    // 检查账号是否被管理员禁用
    if !user.is_active {
        return Err(AppError::account_disabled()
            .with_details(format!("用户 '{}' (ID: {}) 的账号已被管理员禁用", user.username, user.id)));
    }

    // bcrypt 验证密码，密码错误时返回与用户不存在相同的提示
    if !verify(&req.password, &user.password_hash)? {
        return Err(AppError::login_failed()
            .with_details(format!("用户 '{}' 的密码验证失败", user.username)));
    }

    // 根据 remember_me 选项决定 Token 有效期
    // remember_me=true: 7天 × 24小时 = 168小时
    // remember_me=false: 默认 24 小时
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

/// 获取当前登录用户信息
///
/// 通过 JWT Claims 中的 user_id 查询用户，返回不含密码的用户信息。
/// 如果用户已被删除，会返回 404 NotFound。
pub fn get_current_user(pool: &DbPool, user_id: i32) -> AppResult<UserResponse> {
    let mut conn = pool.get()?;
    let user = users::table
        .find(user_id)
        .first::<User>(&mut conn)?;
    Ok(UserResponse::from(user))
}
