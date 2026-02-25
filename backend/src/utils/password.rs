//! 密码安全工具模块
//!
//! 提供密码强度验证功能，确保用户设置的密码满足安全要求。
//! 验证规则通过 `Config` 配置，支持灵活调整。

use crate::config::Config;

/// 密码强度验证结果
pub struct PasswordValidation {
    pub is_valid: bool,
    pub errors: Vec<String>,
}

/// 验证密码强度
///
/// 根据配置检查密码是否满足以下要求：
/// - 最小长度（默认 8 位）
/// - 包含大写字母（可配置）
/// - 包含数字（可配置）
/// - 包含特殊字符（可配置）
/// - 不包含常见弱密码模式
///
/// # 返回
/// `PasswordValidation` 包含验证结果和具体的错误信息列表
pub fn validate_password_strength(password: &str, config: &Config) -> PasswordValidation {
    let mut errors = Vec::new();

    // 长度检查
    if password.len() < config.password_min_length {
        errors.push(format!(
            "密码长度不能少于 {} 个字符（当前 {} 个）",
            config.password_min_length,
            password.len()
        ));
    }

    // 最大长度限制（防止 bcrypt 截断攻击，bcrypt 最多处理 72 字节）
    if password.len() > 72 {
        errors.push("密码长度不能超过 72 个字符".to_string());
    }

    // 大写字母检查
    if config.password_require_uppercase && !password.chars().any(|c| c.is_uppercase()) {
        errors.push("密码必须包含至少一个大写字母".to_string());
    }

    // 数字检查
    if config.password_require_digit && !password.chars().any(|c| c.is_ascii_digit()) {
        errors.push("密码必须包含至少一个数字".to_string());
    }

    // 特殊字符检查
    if config.password_require_special
        && !password.chars().any(|c| "!@#$%^&*()_+-=[]{}|;':\",./<>?".contains(c))
    {
        errors.push("密码必须包含至少一个特殊字符（如 !@#$%^&*）".to_string());
    }

    // 常见弱密码模式检测
    let lower = password.to_lowercase();
    let weak_patterns = [
        "password", "123456", "qwerty", "abc123", "admin",
        "letmein", "welcome", "monkey", "dragon", "master",
        "111111", "000000", "passw0rd",
    ];
    for pattern in &weak_patterns {
        if lower.contains(pattern) {
            errors.push(format!("密码不能包含常见弱密码模式 '{}'", pattern));
            break; // 只报告第一个匹配
        }
    }

    // 连续字符检测（如 "aaa", "111"）
    let chars: Vec<char> = password.chars().collect();
    for window in chars.windows(3) {
        if window[0] == window[1] && window[1] == window[2] {
            errors.push("密码不能包含三个或以上连续相同字符".to_string());
            break;
        }
    }

    PasswordValidation {
        is_valid: errors.is_empty(),
        errors,
    }
}
