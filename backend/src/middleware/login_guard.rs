//! 登录频率限制模块
//!
//! 基于 IP 地址的登录尝试次数限制，防止暴力破解攻击。
//! 与全局 Rate Limiter 独立，专门针对登录接口提供更严格的限制。

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// 登录尝试记录
#[derive(Debug, Clone)]
struct LoginAttempt {
    /// 失败次数
    failed_count: u32,
    /// 窗口起始时间
    window_start: Instant,
    /// 是否被锁定
    locked_until: Option<Instant>,
}

/// 登录频率限制器
///
/// 跟踪每个 IP 的登录失败次数，超过阈值后临时锁定。
/// 锁定时间随失败次数递增（指数退避）。
#[derive(Debug, Clone)]
pub struct LoginRateLimiter {
    attempts: Arc<Mutex<HashMap<String, LoginAttempt>>>,
    /// 每分钟最大登录尝试次数
    max_attempts_per_minute: u32,
    /// 窗口大小（秒）
    window_secs: u64,
}

impl LoginRateLimiter {
    pub fn new(max_attempts_per_minute: u32) -> Self {
        Self {
            attempts: Arc::new(Mutex::new(HashMap::new())),
            max_attempts_per_minute,
            window_secs: 60,
        }
    }

    /// 检查 IP 是否允许登录尝试
    ///
    /// 返回 `Ok(())` 表示允许，`Err((retry_after_secs, message))` 表示被限制
    pub fn check_login_allowed(&self, ip: &str) -> Result<(), (u64, String)> {
        let mut attempts = self.attempts.lock().unwrap();
        let now = Instant::now();
        let window = std::time::Duration::from_secs(self.window_secs);

        // 清理过期记录
        attempts.retain(|_, attempt| {
            if let Some(locked_until) = attempt.locked_until {
                now < locked_until
            } else {
                now.duration_since(attempt.window_start) < window
            }
        });

        let attempt = attempts.entry(ip.to_string()).or_insert(LoginAttempt {
            failed_count: 0,
            window_start: now,
            locked_until: None,
        });

        // 检查是否处于锁定状态
        if let Some(locked_until) = attempt.locked_until {
            if now < locked_until {
                let remaining = locked_until.duration_since(now).as_secs();
                return Err((
                    remaining,
                    format!("登录尝试过于频繁，请在 {} 秒后重试", remaining),
                ));
            } else {
                // 锁定已过期，重置
                attempt.locked_until = None;
                attempt.failed_count = 0;
                attempt.window_start = now;
            }
        }

        // 窗口过期则重置
        if now.duration_since(attempt.window_start) >= window {
            attempt.failed_count = 0;
            attempt.window_start = now;
        }

        if attempt.failed_count >= self.max_attempts_per_minute {
            // 锁定时间：基础 60 秒，每超出一次翻倍，最大 15 分钟
            let lockout_secs = std::cmp::min(
                60 * (1u64 << (attempt.failed_count.saturating_sub(self.max_attempts_per_minute)) as u64),
                900,
            );
            attempt.locked_until = Some(now + std::time::Duration::from_secs(lockout_secs));

            tracing::warn!(
                ip = %ip,
                failed_count = attempt.failed_count,
                lockout_secs = lockout_secs,
                "登录尝试超限，IP 已被临时锁定"
            );

            return Err((
                lockout_secs,
                format!(
                    "登录失败次数过多（{} 次），账号已被临时锁定 {} 秒",
                    attempt.failed_count, lockout_secs
                ),
            ));
        }

        Ok(())
    }

    /// 记录一次登录失败
    pub fn record_failed_attempt(&self, ip: &str) {
        let mut attempts = self.attempts.lock().unwrap();
        let now = Instant::now();

        let attempt = attempts.entry(ip.to_string()).or_insert(LoginAttempt {
            failed_count: 0,
            window_start: now,
            locked_until: None,
        });

        attempt.failed_count += 1;

        tracing::debug!(
            ip = %ip,
            failed_count = attempt.failed_count,
            max = self.max_attempts_per_minute,
            "记录登录失败"
        );
    }

    /// 登录成功后清除失败记录
    pub fn clear_attempts(&self, ip: &str) {
        let mut attempts = self.attempts.lock().unwrap();
        attempts.remove(ip);
    }
}
