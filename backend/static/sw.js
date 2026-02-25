// RustBlog Service Worker — 静态资源缓存 + 离线体验
// 版本号：更新此值以触发缓存刷新
const CACHE_VERSION = 'rustblog-v1';
const STATIC_CACHE = `${CACHE_VERSION}-static`;
const DYNAMIC_CACHE = `${CACHE_VERSION}-dynamic`;

// 预缓存的核心静态资源
const PRECACHE_URLS = [
    '/static/css/style.css',
    '/static/js/app.js',
];

// 需要缓存的 CDN 资源模式
const CDN_PATTERNS = [
    /cdnjs\.cloudflare\.com/,
    /cdn\.tailwindcss\.com/,
];

// 安装：预缓存核心资源
self.addEventListener('install', (event) => {
    event.waitUntil(
        caches.open(STATIC_CACHE)
            .then((cache) => cache.addAll(PRECACHE_URLS))
            .then(() => self.skipWaiting())
    );
});

// 激活：清理旧版本缓存
self.addEventListener('activate', (event) => {
    event.waitUntil(
        caches.keys().then((keys) =>
            Promise.all(
                keys.filter((key) => key !== STATIC_CACHE && key !== DYNAMIC_CACHE)
                    .map((key) => caches.delete(key))
            )
        ).then(() => self.clients.claim())
    );
});

// 请求拦截策略
self.addEventListener('fetch', (event) => {
    const { request } = event;
    const url = new URL(request.url);

    // 仅处理 GET 请求
    if (request.method !== 'GET') return;

    // 跳过 API 请求（不缓存动态数据）
    if (url.pathname.startsWith('/api/')) return;

    // 静态资源：Cache First（本地 /static/ 文件）
    if (url.pathname.startsWith('/static/')) {
        event.respondWith(
            caches.match(request).then((cached) => {
                if (cached) return cached;
                return fetch(request).then((response) => {
                    if (response.ok) {
                        const clone = response.clone();
                        caches.open(STATIC_CACHE).then((cache) => cache.put(request, clone));
                    }
                    return response;
                });
            })
        );
        return;
    }

    // CDN 资源：Cache First + 后台更新
    if (CDN_PATTERNS.some((p) => p.test(url.href))) {
        event.respondWith(
            caches.match(request).then((cached) => {
                const fetchPromise = fetch(request).then((response) => {
                    if (response.ok) {
                        const clone = response.clone();
                        caches.open(STATIC_CACHE).then((cache) => cache.put(request, clone));
                    }
                    return response;
                }).catch(() => cached);

                return cached || fetchPromise;
            })
        );
        return;
    }

    // HTML 页面：Network First + 离线回退
    if (request.headers.get('accept')?.includes('text/html')) {
        event.respondWith(
            fetch(request)
                .then((response) => {
                    if (response.ok) {
                        const clone = response.clone();
                        caches.open(DYNAMIC_CACHE).then((cache) => cache.put(request, clone));
                    }
                    return response;
                })
                .catch(() =>
                    caches.match(request).then((cached) =>
                        cached || new Response(
                            '<!DOCTYPE html><html><head><meta charset="UTF-8"><title>离线</title><style>body{font-family:system-ui;display:flex;align-items:center;justify-content:center;min-height:100vh;margin:0;background:#f9fafb;color:#374151;text-align:center}.c{max-width:400px;padding:2rem}h1{font-size:1.5rem;margin-bottom:0.5rem}p{color:#6b7280;margin-bottom:1.5rem}button{background:#2563eb;color:white;border:none;padding:0.75rem 1.5rem;border-radius:0.5rem;cursor:pointer;font-size:0.875rem}button:hover{background:#1d4ed8}</style></head><body><div class="c"><h1>📡 当前离线</h1><p>请检查网络连接后重试</p><button onclick="location.reload()">重新加载</button></div></body></html>',
                            { headers: { 'Content-Type': 'text/html; charset=utf-8' } }
                        )
                    )
                )
        );
        return;
    }
});
