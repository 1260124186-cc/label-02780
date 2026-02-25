//! 请求频率限制中间件（Rate Limiting）
//!
//! 基于客户端 IP 地址的滑动窗口计数器，防止 API 滥用和暴力破解攻击。
//!
//! 特性：
//! - 内存级计数器，零外部依赖（无需 Redis）
//! - 自动清理过期记录，防止内存泄漏
//! - 支持不同路径配置不同限制（如登录接口更严格）
//! - 返回标准 `X-RateLimit-*` 响应头，方便客户端感知

use actix_web::dev::{Service, ServiceRequest, ServiceResponse, Transform};
use actix_web::{Error, HttpResponse};
use std::collections::HashMap;
use std::future::{self, Ready};
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::time::Instant;

type LocalBoxFuture<T> = Pin<Box<dyn std::future::Future<Output = T> + 'static>>;

/// 单个 IP 的请求记录
#[derive(Debug, Clone)]
struct RequestRecord {
    /// 当前窗口内的请求计数
    count: u32,
    /// 窗口起始时间
    window_start: Instant,
}

/// 频率限制器的共享状态
///
/// 使用 `Arc<Mutex<>>` 在多线程间安全共享。
/// 每个 IP 维护一个独立的滑动窗口计数器。
#[derive(Debug, Clone)]
pub struct RateLimiterState {
    /// IP -> 请求记录 的映射
    records: Arc<Mutex<HashMap<String, RequestRecord>>>,
    /// 每分钟最大请求数
    pub max_requests: u32,
    /// 窗口大小（秒），默认 60 秒
    window_secs: u64,
}

impl RateLimiterState {
    pub fn new(max_requests: u32) -> Self {
        Self {
            records: Arc::new(Mutex::new(HashMap::new())),
            max_requests,
            window_secs: 60,
        }
    }

    /// 检查指定 IP 是否允许请求
    ///
    /// 返回 `(allowed, remaining, reset_secs)`：
    /// - `allowed` — 是否放行
    /// - `remaining` — 剩余可用次数
    /// - `reset_secs` — 窗口重置剩余秒数
    pub fn check_rate_limit(&self, ip: &str) -> (bool, u32, u64) {
        let mut records = self.records.lock().unwrap();
        let now = Instant::now();
        let window = std::time::Duration::from_secs(self.window_secs);

        // 清理过期记录（每次检查时顺便清理，避免内存泄漏）
        records.retain(|_, record| now.duration_since(record.window_start) < window);

        let record = records.entry(ip.to_string()).or_insert(RequestRecord {
            count: 0,
            window_start: now,
        });

        // 如果窗口已过期，重置计数器
        if now.duration_since(record.window_start) >= window {
            record.count = 0;
            record.window_start = now;
        }

        record.count += 1;

        let remaining = self.max_requests.saturating_sub(record.count);
        let elapsed = now.duration_since(record.window_start).as_secs();
        let reset_secs = self.window_secs.saturating_sub(elapsed);

        if record.count > self.max_requests {
            (false, 0, reset_secs)
        } else {
            (true, remaining, reset_secs)
        }
    }
}

/// Rate Limiting 中间件工厂
///
/// 用法：
/// ```rust
/// App::new()
///     .wrap(RateLimiter::new(60)) // 每分钟 60 次
/// ```
pub struct RateLimiter {
    state: RateLimiterState,
}

impl RateLimiter {
    pub fn new(max_requests_per_minute: u32) -> Self {
        Self {
            state: RateLimiterState::new(max_requests_per_minute),
        }
    }
}

impl<S, B> Transform<S, ServiceRequest> for RateLimiter
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<actix_web::body::EitherBody<B>>;
    type Error = Error;
    type Transform = RateLimiterMiddleware<S>;
    type InitError = ();
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        future::ready(Ok(RateLimiterMiddleware {
            service,
            state: self.state.clone(),
        }))
    }
}

pub struct RateLimiterMiddleware<S> {
    service: S,
    state: RateLimiterState,
}

impl<S, B> Service<ServiceRequest> for RateLimiterMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<actix_web::body::EitherBody<B>>;
    type Error = Error;
    type Future = LocalBoxFuture<Result<Self::Response, Self::Error>>;

    fn poll_ready(&self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.service.poll_ready(cx)
    }

    fn call(&self, req: ServiceRequest) -> Self::Future {
        // 提取客户端 IP：优先 X-Forwarded-For（Nginx 代理），回退到连接 IP
        let ip = req
            .headers()
            .get("X-Forwarded-For")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.split(',').next())
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| {
                req.peer_addr()
                    .map(|addr| addr.ip().to_string())
                    .unwrap_or_else(|| "unknown".to_string())
            });

        let (allowed, remaining, reset_secs) = self.state.check_rate_limit(&ip);

        if !allowed {
            tracing::warn!(
                ip = %ip,
                limit = self.state.max_requests,
                "请求频率超限"
            );

            let response = HttpResponse::TooManyRequests()
                .insert_header(("X-RateLimit-Limit", self.state.max_requests.to_string()))
                .insert_header(("X-RateLimit-Remaining", "0"))
                .insert_header(("X-RateLimit-Reset", reset_secs.to_string()))
                .insert_header(("Retry-After", reset_secs.to_string()))
                .json(serde_json::json!({
                    "code": 429,
                    "error_code": "RATE_LIMIT_EXCEEDED",
                    "message": "请求过于频繁，请稍后再试",
                    "details": format!("每分钟最多 {} 次请求，请在 {} 秒后重试", self.state.max_requests, reset_secs)
                }));

            return Box::pin(async move {
                Ok(req.into_response(response).map_into_right_body())
            });
        }

        let fut = self.service.call(req);
        let max_requests = self.state.max_requests;

        Box::pin(async move {
            let mut res = fut.await?;
            // 在正常响应中也附加频率限制信息
            let headers = res.headers_mut();
            headers.insert(
                actix_web::http::header::HeaderName::from_static("x-ratelimit-limit"),
                actix_web::http::header::HeaderValue::from_str(&max_requests.to_string()).unwrap(),
            );
            headers.insert(
                actix_web::http::header::HeaderName::from_static("x-ratelimit-remaining"),
                actix_web::http::header::HeaderValue::from_str(&remaining.to_string()).unwrap(),
            );
            headers.insert(
                actix_web::http::header::HeaderName::from_static("x-ratelimit-reset"),
                actix_web::http::header::HeaderValue::from_str(&reset_secs.to_string()).unwrap(),
            );
            Ok(res.map_into_left_body())
        })
    }
}
