// ===== App Router & Auth =====
const pageTitles = {
    dashboard: '仪表盘', posts: '文章管理', categories: '分类管理',
    comments: '评论管理', users: '用户管理', settings: '系统设置'
};

const pageRenderers = {
    dashboard: renderDashboard, posts: renderPosts, categories: renderCategories,
    comments: renderComments, users: renderUsers, settings: renderSettings
};

// ===== User Dropdown =====
function toggleUserDropdown() {
    const menu = document.getElementById('user-dropdown-menu');
    menu.classList.toggle('hidden');
}
document.addEventListener('click', (e) => {
    const dropdown = document.getElementById('user-dropdown');
    const menu = document.getElementById('user-dropdown-menu');
    if (dropdown && menu && !dropdown.contains(e.target)) {
        menu.classList.add('hidden');
    }
});

// ===== Page Navigation =====
async function navigate(page) {
    if (!getToken()) { showLogin(); return; }
    const content = document.getElementById('main-content');
    const titleText = document.getElementById('page-title-text');
    titleText.textContent = pageTitles[page] || '管理后台';

    // Show skeleton loading instead of spinner
    if (page === 'dashboard') {
        content.innerHTML = `<div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6 mb-8">${skeletonCard(4)}</div>${skeletonTable(3)}`;
    } else {
        content.innerHTML = skeletonTable(5);
    }

    // Update sidebar active state
    document.querySelectorAll('.nav-item').forEach(el => {
        const isActive = el.dataset.page === page;
        el.classList.toggle('bg-gray-800', isActive);
        el.classList.toggle('text-white', isActive);
    });

    try {
        const renderer = pageRenderers[page];
        if (renderer) {
            const html = await renderer();
            content.innerHTML = html;
            // Fade in content
            content.classList.remove('fade-in');
            void content.offsetWidth; // trigger reflow
            content.classList.add('fade-in');
            bindPageEvents(page);
        }
    } catch (err) {
        content.innerHTML = `
            <div class="bg-white rounded-xl shadow-sm p-12 text-center">
                <i class="fas fa-exclamation-triangle text-3xl text-yellow-400 mb-4"></i>
                <p class="text-gray-600 font-medium mb-2">加载失败</p>
                <p class="text-gray-400 text-sm mb-4">${escapeHtml(err.message)}</p>
                <button onclick="navigate('${page}')" class="text-primary-600 text-sm font-medium hover:underline">
                    <i class="fas fa-redo mr-1"></i>重试
                </button>
            </div>`;
    }
    window.location.hash = page;
}

// ===== Page Event Binding =====
function bindPageEvents(page) {
    if (page === 'categories') {
        const form = document.getElementById('category-form');
        if (form) form.addEventListener('submit', handleCategorySubmit);
    }
    if (page === 'settings') {
        const form = document.getElementById('settings-form');
        if (form) form.addEventListener('submit', handleSettingsSubmit);
    }
}

// ===== Auth =====
function showLogin() {
    window.location.href = '/admin/login.html';
}

function logout() {
    apiFetch('/auth/logout', { method: 'POST' }).catch(() => {});
    localStorage.removeItem('token');
    localStorage.removeItem('user');
    showLogin();
}

function handleLogout() {
    showConfirm('确定要退出登录吗？', '退出登录').then(ok => { if (ok) logout(); });
}

// ===== Init =====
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
