// RustBlog Frontend JavaScript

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
    toast.innerHTML = `<i class="fas ${icons[type] || icons.success}"></i><span>${message}</span>`;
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

// ===== User Dropdown =====
function toggleUserDropdown() {
    const menu = document.getElementById('user-dropdown-menu');
    if (menu) menu.classList.toggle('hidden');
}

document.addEventListener('click', (e) => {
    const dropdown = document.getElementById('user-dropdown');
    const menu = document.getElementById('user-dropdown-menu');
    if (dropdown && menu && !dropdown.contains(e.target)) {
        menu.classList.add('hidden');
    }
});

// ===== Auth =====
async function logout() {
    try { await fetch('/api/auth/logout', { method: 'POST' }); } catch (e) {}
    localStorage.removeItem('token');
    localStorage.removeItem('user');
    window.location.href = '/';
}

async function confirmLogout() {
    const ok = await showConfirm('确定要退出登录吗？', '退出登录');
    if (ok) logout();
}

// API helper with auth
async function apiFetch(url, options = {}) {
    const token = localStorage.getItem('token');
    const headers = { 'Content-Type': 'application/json', ...(options.headers || {}) };
    if (token) headers['Authorization'] = `Bearer ${token}`;
    return fetch(url, { ...options, headers });
}

// Format date
function formatDate(dateStr) {
    if (!dateStr) return '-';
    const d = new Date(dateStr);
    return d.toLocaleDateString('zh-CN', { year: 'numeric', month: '2-digit', day: '2-digit' });
}

// Check auth status on page load
document.addEventListener('DOMContentLoaded', () => {
    const token = localStorage.getItem('token');
    if (token) {
        fetch('/api/auth/me', {
            headers: { 'Authorization': `Bearer ${token}` }
        }).then(res => {
            if (!res.ok) {
                localStorage.removeItem('token');
                localStorage.removeItem('user');
            }
        }).catch(() => {});
    }
});
