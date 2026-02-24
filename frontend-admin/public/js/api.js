// API 基础配置 - 通过 Nginx 反向代理到 backend
const API_BASE = '/api';

function getToken() {
    return localStorage.getItem('token');
}

function setToken(token) {
    localStorage.setItem('token', token);
}

function getUser() {
    const u = localStorage.getItem('user');
    return u ? JSON.parse(u) : null;
}

function setUser(user) {
    localStorage.setItem('user', JSON.stringify(user));
}

async function apiFetch(url, options = {}) {
    const token = getToken();
    const headers = { 'Content-Type': 'application/json', ...(options.headers || {}) };
    if (token) headers['Authorization'] = `Bearer ${token}`;
    const res = await fetch(API_BASE + url, { ...options, headers });
    if (res.status === 401) {
        localStorage.removeItem('token');
        localStorage.removeItem('user');
        window.location.href = '/admin/login.html';
        throw new Error('Unauthorized');
    }
    return res;
}

async function apiGet(url) {
    const res = await apiFetch(url);
    return res.json();
}

async function apiPost(url, body) {
    const res = await apiFetch(url, { method: 'POST', body: JSON.stringify(body) });
    return { ok: res.ok, status: res.status, data: await res.json() };
}

async function apiPut(url, body) {
    const res = await apiFetch(url, { method: 'PUT', body: JSON.stringify(body) });
    return { ok: res.ok, status: res.status, data: await res.json() };
}

async function apiDelete(url) {
    const res = await apiFetch(url, { method: 'DELETE' });
    return { ok: res.ok, status: res.status, data: await res.json() };
}

// ===== Toast Notification =====
function showToast(message, type = 'success') {
    const container = document.getElementById('toast-container');
    if (!container) return;
    const colors = { success: 'bg-green-500', error: 'bg-red-500', info: 'bg-blue-500', warning: 'bg-yellow-500 text-yellow-900' };
    const icons = { success: 'fa-check-circle', error: 'fa-times-circle', info: 'fa-info-circle', warning: 'fa-exclamation-circle' };
    const toast = document.createElement('div');
    toast.className = `pointer-events-auto flex items-center gap-2 px-5 py-3 rounded-xl shadow-lg text-white text-sm font-medium transform translate-x-[120%] transition-transform duration-300 ${colors[type] || colors.success}`;
    toast.innerHTML = `<i class="fas ${icons[type] || icons.success}"></i><span>${message}</span>`;
    container.appendChild(toast);
    requestAnimationFrame(() => toast.classList.remove('translate-x-[120%]'));
    setTimeout(() => { toast.classList.add('translate-x-[120%]'); setTimeout(() => toast.remove(), 300); }, 3000);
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

// ===== Custom Select (Element Plus style) =====
function toggleCustomSelect(trigger) {
    const select = trigger.closest('.custom-select');
    const isOpen = select.classList.contains('open');
    // Close all other selects
    document.querySelectorAll('.custom-select.open').forEach(s => s.classList.remove('open'));
    if (!isOpen) select.classList.add('open');
}

function selectOption(option, value, label, hiddenInputId) {
    const select = option.closest('.custom-select');
    const trigger = select.querySelector('.custom-select-trigger span');
    const hiddenInput = document.getElementById(hiddenInputId);
    
    // Update UI
    select.querySelectorAll('.custom-select-option').forEach(o => o.classList.remove('selected'));
    option.classList.add('selected');
    trigger.textContent = label;
    select.classList.remove('open');
    
    // Update hidden input
    if (hiddenInput) hiddenInput.value = value;
}

// Close custom select when clicking outside
document.addEventListener('click', (e) => {
    if (!e.target.closest('.custom-select')) {
        document.querySelectorAll('.custom-select.open').forEach(s => s.classList.remove('open'));
    }
});
