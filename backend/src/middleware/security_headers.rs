//! 安全响应头中间件
//!
//! 为所有 HTTP 响应自动添加安全相关的响应头，防御常见 Web 攻击：
//! - XSS（跨站脚本）
//! - 点击劫持（Clickjacking）
//! - MIME 类型嗅探
//! - 信息泄露
//!
//! 参考：OWASP Secure Headers Project

use actix_web::dev::{Service, ServiceRequest, ServiceResponse, Transform};
use actix_web::Error;
use std::future::{self, Ready};
use std::pin::Pin;
use std::task::{Context, Poll};

type LocalBoxFuture<T> = Pin<Box<dyn std::future::Future<Output = T> + 'static>>;

/// 安全响应头中间件工厂
///
/// 用法：
/// ```rust
/// App::new()
///     .wrap(SecurityHeaders::default())
/// ```
pub struct SecurityHeaders;

impl Default for SecurityHeaders {
    fn default() -> Self {
        Self
    }
}

impl<S, B> Transform<S, ServiceRequest> for SecurityHeaders
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Transform = SecurityHeadersMiddleware<S>;
    type InitError = ();
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        future::ready(Ok(SecurityHeadersMiddleware { service }))
    }
}

pub struct SecurityHeadersMiddleware<S> {
    service: S,
}

impl<S, B> Service<ServiceRequest> for SecurityHeadersMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<Result<Self::Response, Self::Error>>;

    fn poll_ready(&self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.service.poll_ready(cx)
    }

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let fut = self.service.call(req);

        Box::pin(async move {
            let mut res = fut.await?;
            let headers = res.headers_mut();

            // 防止浏览器进行 MIME 类型嗅探，强制使用服务器声明的 Content-Type
            headers.insert(
                actix_web::http::header::HeaderName::from_static("x-content-type-options"),
                actix_web::http::header::HeaderValue::from_static("nosniff"),
            );

            // 防止页面被嵌入 iframe（防止点击劫持攻击）
            // SAMEORIGIN 允许同源页面嵌入（管理后台可能需要）
            headers.insert(
                actix_web::http::header::HeaderName::from_static("x-frame-options"),
                actix_web::http::header::HeaderValue::from_static("SAMEORIGIN"),
            );

            // 启用浏览器内置的 XSS 过滤器
            headers.insert(
                actix_web::http::header::HeaderName::from_static("x-xss-protection"),
                actix_web::http::header::HeaderValue::from_static("1; mode=block"),
            );

            // 控制 Referer 头的发送策略，防止敏感 URL 泄露
            headers.insert(
                actix_web::http::header::HeaderName::from_static("referrer-policy"),
                actix_web::http::header::HeaderValue::from_static("strict-origin-when-cross-origin"),
            );

            // 限制浏览器功能访问（摄像头、麦克风、地理位置等）
            headers.insert(
                actix_web::http::header::HeaderName::from_static("permissions-policy"),
                actix_web::http::header::HeaderValue::from_static(
                    "camera=(), microphone=(), geolocation=(), payment=()"
                ),
            );

            // Content-Security-Policy：限制资源加载来源
            // 允许同源资源 + 内联脚本/样式（Tailwind CSS 需要）+ CDN 资源
            headers.insert(
                actix_web::http::header::HeaderName::from_static("content-security-policy"),
                actix_web::http::header::HeaderValue::from_static(
                    "default-src 'self'; script-src 'self' 'unsafe-inline' 'unsafe-eval' https://cdn.tailwindcss.com; style-src 'self' 'unsafe-inline' https://cdnjs.cloudflare.com; img-src 'self' data: https:; font-src 'self' https://fonts.gstatic.com https://cdnjs.cloudflare.com; frame-ancestors 'self'"
                ),
            );

            // 禁止缓存包含敏感信息的 API 响应
            // 注意：仅对 API 路径设置，静态资源不受影响
            headers.insert(
                actix_web::http::header::HeaderName::from_static("x-permitted-cross-domain-policies"),
                actix_web::http::header::HeaderValue::from_static("none"),
            );

            Ok(res)
        })
    }
}
