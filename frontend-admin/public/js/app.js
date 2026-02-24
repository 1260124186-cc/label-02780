// ===== App Router & Auth =====
const pageTitles = {
    dashboard: '仪表盘', posts: '文章管理', categories: '分类管理',
    comments: '评论管理', users: '用户管理', settings: '系统设置'
};

const pageRenderers = {
    dashboard: renderDashboard, posts: renderPosts, categories: renderCategories,
    comments: renderComments, users: renderUsers, settings: renderSettings
};

// User dropdown toggle
function toggleUserDropdown() {
    const menu = document.getElementById('user-dropdown-menu');
    menu.classList.toggle('hidden');
}

// Close dropdown when clicking outside
document.addEventListener('click', (e) => {
    const dropdown = document.getElementById('user-dropdown');
    const menu = document.getElementById('user-dropdown-menu');
    if (dropdown && menu && !dropdown.contains(e.target)) {
        menu.classList.add('hidden');
    }
});

async function navigate(page) {
    if (!getToken()) { showLogin(); return; }
    const content = document.getElementById('main-content');
    const titleText = document.getElementById('page-title-text');
    titleText.textContent = pageTitles[page] || '管理后台';
    content.innerHTML = '<div class="flex justify-center py-12"><i class="fas fa-spinner fa-spin text-2xl text-gray-400"></i></div>';

    // Update sidebar active state
    document.querySelectorAll('.nav-item').forEach(el => {
        el.classList.toggle('bg-gray-800', el.dataset.page === page);
        el.classList.toggle('text-white', el.dataset.page === page);
    });

    const renderer = pageRenderers[page];
    if (renderer) {
        const html = await renderer();
        content.innerHTML = html;
        // Bind forms after render
        bindPageEvents(page);
    }
    window.location.hash = page;
}

function bindPageEvents(page) {
    if (page === 'settings') {
        const form = document.getElementById('settings-form');
        if (form) form.addEventListener('submit', async (e) => {
            e.preventDefault();
            const inputs = form.querySelectorAll('input[name]');
            const configs = Array.from(inputs).map(i => ({ key: i.name, value: i.value }));
            const result = await apiPut('/admin/configs', { configs });
            if (result.ok) showToast('设置已保存');
            else showToast(result.data.message || '保存失败', 'error');
        });
    }
}

function showLogin() {
    window.location.href = '/admin/login.html';
}

async function logout() {
    try { await apiFetch('/auth/logout', { method: 'POST' }); } catch (e) {}
    localStorage.removeItem('token');
    localStorage.removeItem('user');
    showToast('已退出登录');
    setTimeout(() => showLogin(), 500);
}

function confirmLogout() {
    showConfirm('确定要退出登录吗？', '退出登录').then(ok => { if (ok) logout(); });
}

// Init
(function init() {
    const token = getToken();
    const user = getUser();
    if (!token || !user) {
        showLogin();
        return;
    }
    document.getElementById('current-user').textContent = user.username;
    document.getElementById('dropdown-username').textContent = user.username;
    const hash = window.location.hash.replace('#', '') || 'dashboard';
    navigate(hash);
})();
