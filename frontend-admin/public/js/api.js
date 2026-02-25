// ===== API 基础配置 =====
const API_BASE = '/api';

// ===== Auth Token 管理 =====
function getToken() {
    return localStorage.getItem('token');
}
function setToken(token) {
    localStorage.setItem('token', token);
}
function getUser() {
    const u = localStorage.getItem('user');
    try { return u ? JSON.parse(u) : null; } catch { return null; }
}
function setUser(user) {
    localStorage.setItem('user', JSON.stringify(user));
}

// ===== XSS 防护：HTML 转义 =====
function escapeHtml(str) {
    if (str == null) return '';
    const s = String(str);
    const div = document.createElement('div');
    div.textContent = s;
    return div.innerHTML;
}

// ===== 请求重试配置 =====
const RETRY_CONFIG = {
    maxRetries: 2,
    retryDelay: 1000,       // 首次重试延迟 ms
    retryableStatuses: [502, 503, 504, 0],  // 可重试的状态码（0 = 网络错误）
};

function sleep(ms) {
    return new Promise(resolve => setTimeout(resolve, ms));
}

// ===== 核心请求函数（带重试和超时） =====
async function apiFetch(url, options = {}) {
    const token = getToken();
    const headers = { 'Content-Type': 'application/json', ...(options.headers || {}) };
    if (token) headers['Authorization'] = `Bearer ${token}`;

    const timeout = options.timeout || 15000;
    let lastError;

    for (let attempt = 0; attempt <= RETRY_CONFIG.maxRetries; attempt++) {
        try {
            const controller = new AbortController();
            const timeoutId = setTimeout(() => controller.abort(), timeout);

            const res = await fetch(API_BASE + url, {
                ...options,
                headers,
                signal: controller.signal,
            });
            clearTimeout(timeoutId);

            // 401 → 跳转登录
            if (res.status === 401) {
                localStorage.removeItem('token');
                localStorage.removeItem('user');
                window.location.href = '/admin/login.html';
                throw new Error('Unauthorized');
            }

            // 可重试的服务端错误
            if (RETRY_CONFIG.retryableStatuses.includes(res.status) && attempt < RETRY_CONFIG.maxRetries) {
                lastError = new Error(`HTTP ${res.status}`);
                await sleep(RETRY_CONFIG.retryDelay * (attempt + 1));
                continue;
            }

            return res;
        } catch (err) {
            if (err.name === 'AbortError') {
                lastError = new Error('请求超时');
            } else {
                lastError = err;
            }
            // 网络错误可重试
            if (attempt < RETRY_CONFIG.maxRetries && err.name !== 'AbortError') {
                await sleep(RETRY_CONFIG.retryDelay * (attempt + 1));
                continue;
            }
        }
    }

    throw lastError || new Error('请求失败');
}

// ===== 便捷请求方法 =====
async function apiGet(url) {
    const res = await apiFetch(url);
    if (!res.ok) {
        const data = await res.json().catch(() => ({}));
        throw new Error(data.message || `请求失败 (${res.status})`);
    }
    return res.json();
}

async function apiPost(url, body) {
    const res = await apiFetch(url, { method: 'POST', body: JSON.stringify(body) });
    const data = await res.json().catch(() => ({}));
    return { ok: res.ok, status: res.status, data };
}

async function apiPut(url, body) {
    const res = await apiFetch(url, { method: 'PUT', body: JSON.stringify(body) });
    const data = await res.json().catch(() => ({}));
    return { ok: res.ok, status: res.status, data };
}

async function apiDelete(url) {
    const res = await apiFetch(url, { method: 'DELETE' });
    const data = await res.json().catch(() => ({}));
    return { ok: res.ok, status: res.status, data };
}

// ===== Toast Notification =====
function showToast(message, type = 'success') {
    const container = document.getElementById('toast-container');
    if (!container) return;
    const colors = {
        success: 'bg-green-500',
        error: 'bg-red-500',
        info: 'bg-blue-500',
        warning: 'bg-yellow-500 text-yellow-900'
    };
    const icons = {
        success: 'fa-check-circle',
        error: 'fa-times-circle',
        info: 'fa-info-circle',
        warning: 'fa-exclamation-circle'
    };
    const toast = document.createElement('div');
    toast.className = `pointer-events-auto flex items-center gap-2 px-5 py-3 rounded-xl shadow-lg text-white text-sm font-medium transform translate-x-[120%] transition-transform duration-300 ${colors[type] || colors.success}`;
    toast.setAttribute('role', 'alert');
    toast.innerHTML = `<i class="fas ${icons[type] || icons.success}" aria-hidden="true"></i><span>${escapeHtml(message)}</span>`;
    container.appendChild(toast);
    requestAnimationFrame(() => toast.classList.remove('translate-x-[120%]'));
    setTimeout(() => {
        toast.classList.add('translate-x-[120%]');
        setTimeout(() => toast.remove(), 300);
    }, 3000);
}

// ===== Confirm Modal =====
let _confirmResolve = null;
function showConfirm(message, title) {
    return new Promise(resolve => {
        _confirmResolve = resolve;
        const modal = document.getElementById('confirm-modal');
        if (!modal) { resolve(confirm(message)); return; }
        document.getElementById('confirm-title').textContent = title || '确认操作';
        document.getElementById('confirm-message').textContent = message;
        modal.classList.remove('hidden');
    });
}
function closeConfirmModal(result) {
    const modal = document.getElementById('confirm-modal');
    if (modal) modal.classList.add('hidden');
    if (_confirmResolve) { _confirmResolve(result); _confirmResolve = null; }
}
document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape' && _confirmResolve) closeConfirmModal(false);
});

// ===== Loading State Helper =====
function setButtonLoading(btn, loading, originalText) {
    if (!btn) return;
    if (loading) {
        btn._originalText = btn.innerHTML;
        btn.disabled = true;
        btn.innerHTML = '<i class="fas fa-spinner fa-spin mr-1"></i>处理中...';
    } else {
        btn.disabled = false;
        btn.innerHTML = originalText || btn._originalText || '提交';
    }
}

// ===== Skeleton Loading Template =====
function skeletonCard(count = 3) {
    return Array(count).fill(`
        <div class="bg-white rounded-xl shadow-sm p-6 animate-pulse">
            <div class="h-4 bg-gray-200 rounded w-3/4 mb-3"></div>
            <div class="h-3 bg-gray-200 rounded w-1/2 mb-2"></div>
            <div class="h-3 bg-gray-200 rounded w-2/3"></div>
        </div>
    `).join('');
}

function skeletonTable(rows = 5) {
    return `
    <div class="bg-white rounded-xl shadow-sm overflow-hidden animate-pulse">
        <div class="p-4 border-b border-gray-100">
            <div class="h-4 bg-gray-200 rounded w-1/4"></div>
        </div>
        ${Array(rows).fill(`
        <div class="p-4 border-b border-gray-50 flex gap-4">
            <div class="h-3 bg-gray-200 rounded w-1/6"></div>
            <div class="h-3 bg-gray-200 rounded w-1/3"></div>
            <div class="h-3 bg-gray-200 rounded w-1/4"></div>
            <div class="h-3 bg-gray-200 rounded w-1/6"></div>
        </div>`).join('')}
    </div>`;
}

// ===== Custom Select =====
function toggleCustomSelect(el) {
    el.closest('.custom-select').classList.toggle('open');
}
function selectOption(option) {
    const select = option.closest('.custom-select');
    const trigger = select.querySelector('.custom-select-trigger span');
    const hiddenInput = select.querySelector('input[type="hidden"]');
    const value = option.dataset.value;
    const label = option.textContent.trim();
    select.querySelectorAll('.custom-select-option').forEach(o => o.classList.remove('selected'));
    option.classList.add('selected');
    trigger.textContent = label;
    select.classList.remove('open');
    if (hiddenInput) hiddenInput.value = value;
}
document.addEventListener('click', (e) => {
    if (!e.target.closest('.custom-select')) {
        document.querySelectorAll('.custom-select.open').forEach(s => s.classList.remove('open'));
    }
});

// ===== Client-Side Data Cache =====
// 缓存 GET 请求结果，减少重复请求，提升页面切换速度
const _apiCache = new Map();
const CACHE_TTL = 30000; // 30 秒缓存有效期

function apiCacheGet(key) {
    const entry = _apiCache.get(key);
    if (!entry) return null;
    if (Date.now() - entry.ts > CACHE_TTL) {
        _apiCache.delete(key);
        return null;
    }
    return entry.data;
}

function apiCacheSet(key, data) {
    _apiCache.set(key, { data, ts: Date.now() });
    // 限制缓存大小，超过 50 条时清理最旧的
    if (_apiCache.size > 50) {
        const oldest = _apiCache.keys().next().value;
        _apiCache.delete(oldest);
    }
}

function apiCacheInvalidate(prefix) {
    if (!prefix) { _apiCache.clear(); return; }
    for (const key of _apiCache.keys()) {
        if (key.startsWith(prefix)) _apiCache.delete(key);
    }
}

// 带缓存的 GET 请求
async function apiGetCached(url, ttl) {
    const cached = apiCacheGet(url);
    if (cached) return cached;
    const data = await apiGet(url);
    apiCacheSet(url, data);
    return data;
}

// ===== Batch Operations Helper =====
// 批量操作：并行执行多个 API 请求
async function apiBatch(operations) {
    const results = await Promise.allSettled(operations);
    const succeeded = results.filter(r => r.status === 'fulfilled' && r.value.ok).length;
    const failed = results.length - succeeded;
    return { succeeded, failed, results };
}

// 批量删除
async function batchDelete(url, ids) {
    const ops = ids.map(id => apiDelete(`${url}/${id}`));
    return apiBatch(ops);
}

// 批量审核评论
async function batchApproveComments(ids) {
    const ops = ids.map(id => apiPut(`/comments/${id}/approve`, {}));
    return apiBatch(ops);
}

async function batchRejectComments(ids) {
    const ops = ids.map(id => apiPut(`/comments/${id}/reject`, {}));
    return apiBatch(ops);
}
