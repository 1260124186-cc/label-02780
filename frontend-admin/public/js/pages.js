// ===== Dashboard Page =====
async function renderDashboard() {
    try {
        const stats = await apiGetCached('/admin/stats');
        return `
        <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6 mb-8">
            <div class="bg-white rounded-xl shadow-sm p-6 border-2 border-transparent hover:border-blue-500 cursor-pointer group transition-colors">
                <div class="flex items-center justify-between">
                    <div><p class="text-sm text-gray-500">总用户数</p><p class="text-3xl font-bold text-gray-900 mt-1">${escapeHtml(stats.total_users)}</p></div>
                    <div class="w-12 h-12 bg-blue-50 rounded-xl flex items-center justify-center"><i class="fas fa-users text-blue-500 text-xl"></i></div>
                </div>
            </div>
            <div class="bg-white rounded-xl shadow-sm p-6 border-2 border-transparent hover:border-green-500 cursor-pointer group transition-colors">
                <div class="flex items-center justify-between">
                    <div><p class="text-sm text-gray-500">文章总数</p><p class="text-3xl font-bold text-gray-900 mt-1">${escapeHtml(stats.total_posts)}</p></div>
                    <div class="w-12 h-12 bg-green-50 rounded-xl flex items-center justify-center"><i class="fas fa-file-alt text-green-500 text-xl"></i></div>
                </div>
                <p class="text-xs text-gray-400 mt-2">已发布: ${escapeHtml(stats.total_published_posts)}</p>
            </div>
            <div class="bg-white rounded-xl shadow-sm p-6 border-2 border-transparent hover:border-yellow-500 cursor-pointer group transition-colors">
                <div class="flex items-center justify-between">
                    <div><p class="text-sm text-gray-500">评论总数</p><p class="text-3xl font-bold text-gray-900 mt-1">${escapeHtml(stats.total_comments)}</p></div>
                    <div class="w-12 h-12 bg-yellow-50 rounded-xl flex items-center justify-center"><i class="fas fa-comments text-yellow-500 text-xl"></i></div>
                </div>
                <p class="text-xs text-gray-400 mt-2">待审核: ${escapeHtml(stats.pending_comments)}</p>
            </div>
            <div class="bg-white rounded-xl shadow-sm p-6 border-2 border-transparent hover:border-purple-500 cursor-pointer group">
                <div class="flex items-center justify-between">
                    <div><p class="text-sm text-gray-500">总浏览量</p><p class="text-3xl font-bold text-gray-900 mt-1">${escapeHtml(stats.total_views)}</p></div>
                    <div class="w-12 h-12 bg-purple-50 rounded-xl flex items-center justify-center"><i class="fas fa-eye text-purple-500 text-xl"></i></div>
                </div>
            </div>
        </div>
        <div class="bg-white rounded-xl shadow-sm">
            <div class="px-6 py-4 border-b border-gray-100 flex items-center justify-between">
                <h2 class="font-bold text-gray-900">最近文章</h2>
                <a href="#posts" onclick="navigate('posts')" class="text-sm text-primary-600 hover:text-primary-700 flex items-center gap-1">
                    <span>查看全部</span>
                    <i class="fas fa-arrow-right text-xs"></i>
                </a>
            </div>
            <table class="w-full">
                <thead class="bg-gray-50"><tr>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">标题</th>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">状态</th>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">浏览</th>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">创建时间</th>
                </tr></thead>
                <tbody class="divide-y divide-gray-100">
                    ${(stats.recent_posts || []).length === 0 ? `
                    <tr><td colspan="4" class="px-6 py-12 text-center text-gray-400"><i class="fas fa-inbox text-3xl mb-2"></i><p>暂无文章</p></td></tr>` :
                    (stats.recent_posts || []).map((p, i) => `
                    <tr class="hover:bg-gray-50 ${i % 2 === 1 ? 'bg-gray-50/50' : ''}">
                        <td class="px-6 py-4 text-sm font-medium text-gray-900">${escapeHtml(p.title)}</td>
                        <td class="px-6 py-4"><span class="${p.status === 'published' ? 'bg-green-50 text-green-700' : 'bg-yellow-50 text-yellow-700'} text-xs px-2 py-1 rounded-full">${p.status === 'published' ? '已发布' : '草稿'}</span></td>
                        <td class="px-6 py-4 text-sm text-gray-500">${p.view_count}</td>
                        <td class="px-6 py-4 text-sm text-gray-500">${new Date(p.created_at).toLocaleDateString()}</td>
                    </tr>`).join('')}
                </tbody>
            </table>
        </div>`;
    } catch (e) { return '<p class="text-red-500">加载失败</p>'; }
}

// ===== Posts Page =====
let postsCurrentPage = 1;
let postsFilter = { status: '', keyword: '' };

async function renderPosts() {
    try {
        const data = await apiGetCached('/admin/posts');
        const filteredPosts = data.posts.filter(p => {
            if (postsFilter.status && p.status !== postsFilter.status) return false;
            if (postsFilter.keyword && !p.title.toLowerCase().includes(postsFilter.keyword.toLowerCase())) return false;
            return true;
        });
        const pageSize = 10;
        const totalPages = Math.max(1, Math.ceil(filteredPosts.length / pageSize));
        const paginatedPosts = filteredPosts.slice((postsCurrentPage - 1) * pageSize, postsCurrentPage * pageSize);

        return `
        <div class="flex flex-col sm:flex-row justify-between items-start sm:items-center gap-4 mb-6">
            <div class="flex items-center gap-3">
                <input type="text" id="posts-search" placeholder="搜索文章标题..." value="${postsFilter.keyword}"
                    onchange="postsFilter.keyword=this.value;postsCurrentPage=1;navigate('posts')"
                    onkeydown="if(event.key==='Enter'){this.blur()}"
                    class="border border-gray-200 rounded-lg px-3 py-2 text-sm w-48 focus:outline-none focus:ring-2 focus:ring-primary-500">
                <div class="custom-select" data-value="${postsFilter.status}">
                    <div class="custom-select-trigger" onclick="toggleCustomSelect(this)">
                        <span>${postsFilter.status === 'published' ? '已发布' : postsFilter.status === 'draft' ? '草稿' : '全部状态'}</span>
                        <i class="fas fa-chevron-down"></i>
                    </div>
                    <div class="custom-select-options">
                        <div class="custom-select-option ${postsFilter.status === '' ? 'selected' : ''}" onclick="postsFilter.status='';postsCurrentPage=1;navigate('posts')">全部状态</div>
                        <div class="custom-select-option ${postsFilter.status === 'published' ? 'selected' : ''}" onclick="postsFilter.status='published';postsCurrentPage=1;navigate('posts')">已发布</div>
                        <div class="custom-select-option ${postsFilter.status === 'draft' ? 'selected' : ''}" onclick="postsFilter.status='draft';postsCurrentPage=1;navigate('posts')">草稿</div>
                    </div>
                </div>
                <button onclick="resetPostsFilter()" class="px-3 py-2 border border-gray-200 rounded-lg text-sm text-gray-600 hover:bg-gray-50 transition">
                    <i class="fas fa-redo mr-1"></i>重置筛选
                </button>
                <span class="text-gray-500 text-sm">共 ${filteredPosts.length} 篇</span>
            </div>
            <button onclick="showPostEditor()" class="bg-primary-600 text-white px-4 py-2 rounded-lg text-sm font-medium hover:bg-primary-700 transition">
                <i class="fas fa-plus mr-1"></i>新建文章
            </button>
        </div>
        <div class="bg-white rounded-xl shadow-sm overflow-hidden">
            <table class="w-full">
                <thead class="bg-gray-50"><tr>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">标题</th>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">作者</th>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">状态</th>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">浏览</th>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">日期</th>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">操作</th>
                </tr></thead>
                <tbody class="divide-y divide-gray-100">
                    ${paginatedPosts.length === 0 ? `
                    <tr><td colspan="6" class="px-6 py-12 text-center text-gray-400"><i class="fas fa-inbox text-3xl mb-2"></i><p>暂无数据</p></td></tr>` :
                    paginatedPosts.map((p, i) => `
                    <tr class="hover:bg-gray-50 ${i % 2 === 1 ? 'bg-gray-50/50' : ''}">
                        <td class="px-6 py-4 text-sm font-medium text-gray-900">${escapeHtml(p.title)}</td>
                        <td class="px-6 py-4 text-sm text-gray-500">${escapeHtml(p.author.username)}</td>
                        <td class="px-6 py-4"><span class="${p.status === 'published' ? 'bg-green-50 text-green-700' : 'bg-yellow-50 text-yellow-700'} text-xs px-2 py-1 rounded-full">${p.status === 'published' ? '已发布' : '草稿'}</span></td>
                        <td class="px-6 py-4 text-sm text-gray-500">${p.view_count}</td>
                        <td class="px-6 py-4 text-sm text-gray-500">${new Date(p.created_at).toLocaleDateString()}</td>
                        <td class="px-6 py-4"><div class="flex gap-3">
                            <button onclick="showPostEditor(${p.id})" class="text-primary-600 hover:text-primary-700 text-sm" title="编辑"><i class="fas fa-edit"></i></button>
                            <button onclick="deletePost(${p.id})" class="text-red-500 hover:text-red-600 text-sm" title="删除"><i class="fas fa-trash"></i></button>
                        </div></td>
                    </tr>`).join('')}
                </tbody>
            </table>
            <div class="px-6 py-4 border-t border-gray-100 flex items-center justify-between">
                <span class="text-sm text-gray-500">第 ${postsCurrentPage} / ${totalPages} 页，共 ${filteredPosts.length} 条</span>
                <div class="flex gap-2">
                    <button onclick="postsCurrentPage=Math.max(1,postsCurrentPage-1);navigate('posts')"
                        class="px-3 py-1.5 text-sm border border-gray-200 rounded-lg hover:bg-gray-50 disabled:opacity-50 disabled:cursor-not-allowed" ${postsCurrentPage === 1 ? 'disabled' : ''}>上一页</button>
                    <button onclick="postsCurrentPage=Math.min(${totalPages},postsCurrentPage+1);navigate('posts')"
                        class="px-3 py-1.5 text-sm border border-gray-200 rounded-lg hover:bg-gray-50 disabled:opacity-50 disabled:cursor-not-allowed" ${postsCurrentPage === totalPages ? 'disabled' : ''}>下一页</button>
                </div>
            </div>
        </div>`;
    } catch (e) { return '<p class="text-red-500">加载失败</p>'; }
}

async function showPostEditor(postId) {
    let post = null, categories = [], tags = [];
    try {
        categories = await apiGet('/categories');
        tags = await apiGet('/tags');
        if (postId) {
            post = await apiGet(`/admin/posts/${postId}`);
        }
    } catch (e) { console.error(e); }

    const content = document.getElementById('main-content');
    document.getElementById('page-title-text').textContent = post ? '编辑文章' : '新建文章';
    content.innerHTML = `
    <form id="post-form">
        <div class="grid grid-cols-1 lg:grid-cols-3 gap-6">
            <div class="lg:col-span-2 flex">
                <div class="bg-white rounded-xl shadow-sm p-6 w-full flex flex-col">
                    <div class="mb-4">
                        <label class="block text-sm font-medium text-gray-700 mb-1">文章标题</label>
                        <input type="text" id="post-title" value="${post?.title || ''}" required class="w-full border border-gray-200 rounded-lg px-4 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-primary-500" placeholder="输入文章标题...">
                    </div>
                    <div class="flex-1 flex flex-col">
                        <label class="block text-sm font-medium text-gray-700 mb-1">文章内容 (Markdown)</label>
                        <textarea id="post-content" class="flex-1 w-full border border-gray-200 rounded-lg px-4 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-primary-500 font-mono min-h-[280px]" placeholder="使用 Markdown 格式编写...">${post?.content || ''}</textarea>
                    </div>
                </div>
            </div>
            <div class="flex">
                <div class="bg-white rounded-xl shadow-sm p-6 w-full flex flex-col">
                    <h3 class="font-bold text-gray-900 mb-4">发布设置</h3>
                    <div class="space-y-4 flex-1">
                        <div>
                            <label class="block text-sm font-medium text-gray-700 mb-1">状态</label>
                            <div class="custom-select" data-value="${post?.status || 'draft'}">
                                <div class="custom-select-trigger" onclick="toggleCustomSelect(this)">
                                    <span>${post?.status === 'published' ? '发布' : '草稿'}</span>
                                    <i class="fas fa-chevron-down"></i>
                                </div>
                                <div class="custom-select-options">
                                    <div class="custom-select-option ${!post || post?.status === 'draft' ? 'selected' : ''}" onclick="selectOption(this, 'draft', '草稿', 'post-status')">草稿</div>
                                    <div class="custom-select-option ${post?.status === 'published' ? 'selected' : ''}" onclick="selectOption(this, 'published', '发布', 'post-status')">发布</div>
                                </div>
                            </div>
                            <input type="hidden" id="post-status" value="${post?.status || 'draft'}">
                        </div>
                        <div>
                            <label class="block text-sm font-medium text-gray-700 mb-1">分类</label>
                            <div class="custom-select" data-value="${post?.category?.id || ''}">
                                <div class="custom-select-trigger" onclick="toggleCustomSelect(this)">
                                    <span>${post?.category?.name || '无分类'}</span>
                                    <i class="fas fa-chevron-down"></i>
                                </div>
                                <div class="custom-select-options">
                                    <div class="custom-select-option ${!post?.category ? 'selected' : ''}" onclick="selectOption(this, '', '无分类', 'post-category')">无分类</div>
                                    ${categories.map(c => `<div class="custom-select-option ${post?.category?.id === c.id ? 'selected' : ''}" onclick="selectOption(this, '${c.id}', '${c.name}', 'post-category')">${c.name}</div>`).join('')}
                                </div>
                            </div>
                            <input type="hidden" id="post-category" value="${post?.category?.id || ''}">
                        </div>
                        <div>
                            <label class="block text-sm font-medium text-gray-700 mb-1">标签</label>
                            <div class="flex flex-wrap gap-2">
                                ${tags.map(t => `<label class="flex items-center gap-1 text-sm bg-gray-50 px-3 py-1.5 rounded-full cursor-pointer hover:bg-primary-50">
                                    <input type="checkbox" name="tag_ids" value="${t.id}" class="rounded border-gray-300 text-primary-600" ${post?.tags?.some(pt => pt.id === t.id) ? 'checked' : ''}>${t.name}
                                </label>`).join('')}
                            </div>
                        </div>
                    </div>
                    <div class="flex gap-3 mt-6">
                        <button type="submit" class="flex-1 bg-primary-600 text-white py-2.5 rounded-lg text-sm font-medium hover:bg-primary-700 transition"><i class="fas fa-save mr-1"></i>保存</button>
                        <button type="button" onclick="navigate('posts')" class="px-4 py-2.5 border border-gray-200 rounded-lg text-sm text-gray-600 hover:bg-gray-50">取消</button>
                    </div>
                </div>
            </div>
        </div>
    </form>`;

    document.getElementById('post-form').addEventListener('submit', async (e) => {
        e.preventDefault();
        const tagEls = document.querySelectorAll('input[name="tag_ids"]:checked');
        const body = {
            title: document.getElementById('post-title').value,
            content: document.getElementById('post-content').value,
            status: document.getElementById('post-status').value,
            category_id: document.getElementById('post-category').value ? parseInt(document.getElementById('post-category').value) : null,
            tag_ids: Array.from(tagEls).map(el => parseInt(el.value)),
            cover_image: null
        };
        const result = postId ? await apiPut(`/posts/${postId}`, body) : await apiPost('/posts', body);
        if (result.ok) { apiCacheInvalidate('/admin/posts'); apiCacheInvalidate('/admin/stats'); showToast(postId ? '文章更新成功' : '文章创建成功'); navigate('posts'); }
        else showToast(result.data.message || '保存失败', 'error');
    });
}

async function deletePost(id) {
    const ok = await showConfirm('确定要删除这篇文章吗？', '删除文章');
    if (!ok) return;
    const result = await apiDelete(`/posts/${id}`);
    if (result.ok) { apiCacheInvalidate('/admin/posts'); apiCacheInvalidate('/admin/stats'); showToast('文章删除成功'); navigate('posts'); }
    else showToast(result.data.message || '删除失败', 'error');
}

function resetPostsFilter() {
    postsFilter = { status: '', keyword: '' };
    postsCurrentPage = 1;
    navigate('posts');
}

// ===== Users Page =====
let usersCurrentPage = 1;
let usersFilter = { role: '', keyword: '' };

async function renderUsers() {
    try {
        const data = await apiGetCached('/users');
        const filteredUsers = data.users.filter(u => {
            if (usersFilter.role && u.role !== usersFilter.role) return false;
            if (usersFilter.keyword && !u.username.toLowerCase().includes(usersFilter.keyword.toLowerCase()) && !u.email.toLowerCase().includes(usersFilter.keyword.toLowerCase())) return false;
            return true;
        });
        const pageSize = 10;
        const totalPages = Math.max(1, Math.ceil(filteredUsers.length / pageSize));
        const paginatedUsers = filteredUsers.slice((usersCurrentPage - 1) * pageSize, usersCurrentPage * pageSize);

        return `
        <div class="flex flex-col sm:flex-row justify-between items-start sm:items-center gap-4 mb-6">
            <div class="flex items-center gap-3">
                <input type="text" id="users-search" placeholder="搜索用户名/邮箱..." value="${usersFilter.keyword}"
                    onchange="usersFilter.keyword=this.value;usersCurrentPage=1;navigate('users')"
                    onkeydown="if(event.key==='Enter'){this.blur()}"
                    class="border border-gray-200 rounded-lg px-3 py-2 text-sm w-48 focus:outline-none focus:ring-2 focus:ring-primary-500">
                <div class="custom-select" data-value="${usersFilter.role}">
                    <div class="custom-select-trigger" onclick="toggleCustomSelect(this)">
                        <span>${usersFilter.role === 'admin' ? '管理员' : usersFilter.role === 'user' ? '普通用户' : '全部角色'}</span>
                        <i class="fas fa-chevron-down"></i>
                    </div>
                    <div class="custom-select-options">
                        <div class="custom-select-option ${usersFilter.role === '' ? 'selected' : ''}" onclick="usersFilter.role='';usersCurrentPage=1;navigate('users')">全部角色</div>
                        <div class="custom-select-option ${usersFilter.role === 'admin' ? 'selected' : ''}" onclick="usersFilter.role='admin';usersCurrentPage=1;navigate('users')">管理员</div>
                        <div class="custom-select-option ${usersFilter.role === 'user' ? 'selected' : ''}" onclick="usersFilter.role='user';usersCurrentPage=1;navigate('users')">普通用户</div>
                    </div>
                </div>
                <button onclick="resetUsersFilter()" class="px-3 py-2 border border-gray-200 rounded-lg text-sm text-gray-600 hover:bg-gray-50 transition">
                    <i class="fas fa-redo mr-1"></i>重置筛选
                </button>
                <span class="text-gray-500 text-sm">共 ${filteredUsers.length} 人</span>
            </div>
        </div>
        <div class="bg-white rounded-xl shadow-sm overflow-hidden">
            <table class="w-full">
                <thead class="bg-gray-50"><tr>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">ID</th>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">用户名</th>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">邮箱</th>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">角色</th>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">状态</th>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">注册时间</th>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">操作</th>
                </tr></thead>
                <tbody class="divide-y divide-gray-100">
                    ${paginatedUsers.length === 0 ? `
                    <tr><td colspan="7" class="px-6 py-12 text-center text-gray-400"><i class="fas fa-inbox text-3xl mb-2"></i><p>暂无数据</p></td></tr>` :
                    paginatedUsers.map((u, i) => `
                    <tr class="hover:bg-gray-50 ${i % 2 === 1 ? 'bg-gray-50/50' : ''}">
                        <td class="px-6 py-4 text-sm text-gray-500">${u.id}</td>
                        <td class="px-6 py-4 text-sm font-medium text-gray-900">${escapeHtml(u.username)}</td>
                        <td class="px-6 py-4 text-sm text-gray-500">${escapeHtml(u.email)}</td>
                        <td class="px-6 py-4"><span class="${u.role === 'admin' ? 'bg-purple-50 text-purple-700' : 'bg-gray-50 text-gray-700'} text-xs px-2 py-1 rounded-full">${escapeHtml(u.role)}</span></td>
                        <td class="px-6 py-4"><span class="${u.is_active ? 'bg-green-50 text-green-700' : 'bg-red-50 text-red-700'} text-xs px-2 py-1 rounded-full">${u.is_active ? '启用' : '禁用'}</span></td>
                        <td class="px-6 py-4 text-sm text-gray-500">${new Date(u.created_at).toLocaleDateString()}</td>
                        <td class="px-6 py-4"><button onclick="toggleUser(${u.id})" class="text-sm ${u.is_active ? 'text-red-500' : 'text-green-500'} hover:underline">${u.is_active ? '禁用' : '启用'}</button></td>
                    </tr>`).join('')}
                </tbody>
            </table>
            <div class="px-6 py-4 border-t border-gray-100 flex items-center justify-between">
                <span class="text-sm text-gray-500">第 ${usersCurrentPage} / ${totalPages} 页，共 ${filteredUsers.length} 条</span>
                <div class="flex gap-2">
                    <button onclick="usersCurrentPage=Math.max(1,usersCurrentPage-1);navigate('users')"
                        class="px-3 py-1.5 text-sm border border-gray-200 rounded-lg hover:bg-gray-50 disabled:opacity-50 disabled:cursor-not-allowed" ${usersCurrentPage === 1 ? 'disabled' : ''}>上一页</button>
                    <button onclick="usersCurrentPage=Math.min(${totalPages},usersCurrentPage+1);navigate('users')"
                        class="px-3 py-1.5 text-sm border border-gray-200 rounded-lg hover:bg-gray-50 disabled:opacity-50 disabled:cursor-not-allowed" ${usersCurrentPage === totalPages ? 'disabled' : ''}>下一页</button>
                </div>
            </div>
        </div>`;
    } catch (e) { return '<p class="text-red-500">加载失败</p>'; }
}

async function toggleUser(id) {
    const result = await apiPut(`/users/${id}/toggle`, {});
    if (result.ok) { apiCacheInvalidate('/users'); showToast(result.data.message || '操作成功'); navigate('users'); }
    else showToast(result.data.message || '操作失败', 'error');
}

function resetUsersFilter() {
    usersFilter = { role: '', keyword: '' };
    usersCurrentPage = 1;
    navigate('users');
}

// ===== Categories Page =====
let categoriesCurrentPage = 1;
let categoriesFilter = { keyword: '' };
let editingCategory = null;

async function renderCategories() {
    try {
        const categories = await apiGetCached('/categories');
        const filteredCategories = categories.filter(c => {
            if (categoriesFilter.keyword && !c.name.toLowerCase().includes(categoriesFilter.keyword.toLowerCase())) return false;
            return true;
        });
        const pageSize = 10;
        const totalPages = Math.max(1, Math.ceil(filteredCategories.length / pageSize));
        const paginatedCategories = filteredCategories.slice((categoriesCurrentPage - 1) * pageSize, categoriesCurrentPage * pageSize);

        return `
        <div class="flex flex-col sm:flex-row justify-between items-start sm:items-center gap-4 mb-6">
            <div class="flex items-center gap-3">
                <input type="text" id="categories-search" placeholder="搜索分类名称..." value="${categoriesFilter.keyword}"
                    onchange="categoriesFilter.keyword=this.value;categoriesCurrentPage=1;navigate('categories')"
                    onkeydown="if(event.key==='Enter'){this.blur()}"
                    class="border border-gray-200 rounded-lg px-3 py-2 text-sm w-48 focus:outline-none focus:ring-2 focus:ring-primary-500">
                <button onclick="resetCategoriesFilter()" class="px-3 py-2 border border-gray-200 rounded-lg text-sm text-gray-600 hover:bg-gray-50 transition">
                    <i class="fas fa-redo mr-1"></i>重置筛选
                </button>
                <span class="text-gray-500 text-sm">共 ${filteredCategories.length} 个分类</span>
            </div>
            <button onclick="showCategoryModal()" class="bg-primary-600 text-white px-4 py-2 rounded-lg text-sm font-medium hover:bg-primary-700 transition">
                <i class="fas fa-plus mr-1"></i>新建分类
            </button>
        </div>
        <div class="bg-white rounded-xl shadow-sm overflow-hidden">
            <table class="w-full">
                <thead class="bg-gray-50"><tr>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">名称</th>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">别名</th>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">描述</th>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">操作</th>
                </tr></thead>
                <tbody class="divide-y divide-gray-100">
                    ${paginatedCategories.length === 0 ? `
                    <tr><td colspan="4" class="px-6 py-12 text-center text-gray-400"><i class="fas fa-inbox text-3xl mb-2"></i><p>暂无数据</p></td></tr>` :
                    paginatedCategories.map((c, i) => `
                    <tr class="hover:bg-gray-50 ${i % 2 === 1 ? 'bg-gray-50/50' : ''}">
                        <td class="px-6 py-4 text-sm font-medium text-gray-900">${escapeHtml(c.name)}</td>
                        <td class="px-6 py-4 text-sm text-gray-500">${escapeHtml(c.slug)}</td>
                        <td class="px-6 py-4 text-sm text-gray-500">${escapeHtml(c.description || '-')}</td>
                        <td class="px-6 py-4"><div class="flex gap-3">
                            <button onclick="showCategoryModal(${c.id}, '${c.name.replace(/'/g, "\\'")}', '${(c.description || '').replace(/'/g, "\\'")}')" class="text-primary-600 hover:text-primary-700 text-sm" title="编辑"><i class="fas fa-edit"></i></button>
                            <button onclick="deleteCategory(${c.id})" class="text-red-500 hover:text-red-600 text-sm" title="删除"><i class="fas fa-trash"></i></button>
                        </div></td>
                    </tr>`).join('')}
                </tbody>
            </table>
            <div class="px-6 py-4 border-t border-gray-100 flex items-center justify-between">
                <span class="text-sm text-gray-500">第 ${categoriesCurrentPage} / ${totalPages} 页，共 ${filteredCategories.length} 条</span>
                <div class="flex gap-2">
                    <button onclick="categoriesCurrentPage=Math.max(1,categoriesCurrentPage-1);navigate('categories')"
                        class="px-3 py-1.5 text-sm border border-gray-200 rounded-lg hover:bg-gray-50 disabled:opacity-50 disabled:cursor-not-allowed" ${categoriesCurrentPage === 1 ? 'disabled' : ''}>上一页</button>
                    <button onclick="categoriesCurrentPage=Math.min(${totalPages},categoriesCurrentPage+1);navigate('categories')"
                        class="px-3 py-1.5 text-sm border border-gray-200 rounded-lg hover:bg-gray-50 disabled:opacity-50 disabled:cursor-not-allowed" ${categoriesCurrentPage === totalPages ? 'disabled' : ''}>下一页</button>
                </div>
            </div>
        </div>

        <!-- Category Modal -->
        <div id="category-modal" class="fixed inset-0 z-[9998] hidden">
            <div class="absolute inset-0 bg-black/40 backdrop-blur-sm" onclick="closeCategoryModal()"></div>
            <div class="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 bg-white rounded-2xl shadow-2xl p-6 w-full max-w-md">
                <h3 id="category-modal-title" class="text-lg font-bold text-gray-900 mb-4">新建分类</h3>
                <form id="category-form" class="space-y-4">
                    <input type="hidden" id="category-id" value="">
                    <div>
                        <label class="block text-sm font-medium text-gray-700 mb-1">名称</label>
                        <input type="text" id="category-name" required class="w-full border border-gray-200 rounded-lg px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-primary-500">
                    </div>
                    <div>
                        <label class="block text-sm font-medium text-gray-700 mb-1">描述</label>
                        <textarea id="category-desc" rows="3" class="w-full border border-gray-200 rounded-lg px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-primary-500"></textarea>
                    </div>
                    <div class="flex gap-3 pt-2">
                        <button type="button" onclick="closeCategoryModal()" class="flex-1 px-4 py-2.5 border border-gray-200 rounded-lg text-sm font-medium text-gray-700 hover:bg-gray-50 transition">取消</button>
                        <button type="submit" class="flex-1 px-4 py-2.5 bg-primary-600 text-white rounded-lg text-sm font-medium hover:bg-primary-700 transition">保存</button>
                    </div>
                </form>
            </div>
        </div>`;
    } catch (e) { return '<p class="text-red-500">加载失败</p>'; }
}

function showCategoryModal(id = null, name = '', desc = '') {
    const modal = document.getElementById('category-modal');
    const title = document.getElementById('category-modal-title');
    document.getElementById('category-id').value = id || '';
    document.getElementById('category-name').value = name;
    document.getElementById('category-desc').value = desc;
    title.textContent = id ? '编辑分类' : '新建分类';
    modal.classList.remove('hidden');

    // Bind form submit
    const form = document.getElementById('category-form');
    form.onsubmit = async (e) => {
        e.preventDefault();
        const submitBtn = form.querySelector('button[type="submit"]');
        const catId = document.getElementById('category-id').value;
        const catName = document.getElementById('category-name').value.trim();
        const catDesc = document.getElementById('category-desc').value;

        if (!catName) {
            showToast('请输入分类名称', 'error');
            return;
        }

        // 禁用按钮防止重复提交
        if (submitBtn) {
            submitBtn.disabled = true;
            submitBtn.innerHTML = '<i class="fas fa-spinner fa-spin mr-1"></i>保存中...';
        }

        try {
            const body = {
                name: catName,
                description: catDesc || null
            };
            const result = catId ? await apiPut(`/categories/${catId}`, body) : await apiPost('/categories', body);
            if (result.ok) {
                apiCacheInvalidate('/categories');
                showToast(catId ? '分类更新成功' : '分类创建成功');
                closeCategoryModal();
                navigate('categories');
            } else {
                showToast(result.data.message || '操作失败', 'error');
            }
        } catch (err) {
            showToast('网络错误，请重试', 'error');
        } finally {
            if (submitBtn) {
                submitBtn.disabled = false;
                submitBtn.innerHTML = '保存';
            }
        }
    };
}

function closeCategoryModal() {
    const modal = document.getElementById('category-modal');
    if (modal) modal.classList.add('hidden');
}

async function deleteCategory(id) {
    const ok = await showConfirm('确定删除此分类？', '删除分类');
    if (!ok) return;
    const result = await apiDelete(`/categories/${id}`);
    if (result.ok) { apiCacheInvalidate('/categories'); showToast('分类删除成功'); navigate('categories'); }
    else showToast(result.data.message || '删除失败', 'error');
}

function resetCategoriesFilter() {
    categoriesFilter = { keyword: '' };
    categoriesCurrentPage = 1;
    navigate('categories');
}

// ===== Comments Page =====
let commentsCurrentPage = 1;
let commentsFilter = { status: '', keyword: '' };

async function renderComments() {
    try {
        const data = await apiGetCached('/admin/comments');
        const filteredComments = data.comments.filter(c => {
            if (commentsFilter.status && c.status !== commentsFilter.status) return false;
            if (commentsFilter.keyword && !c.content.toLowerCase().includes(commentsFilter.keyword.toLowerCase())) return false;
            return true;
        });
        const pageSize = 10;
        const totalPages = Math.max(1, Math.ceil(filteredComments.length / pageSize));
        const paginatedComments = filteredComments.slice((commentsCurrentPage - 1) * pageSize, commentsCurrentPage * pageSize);

        return `
        <div class="flex flex-col sm:flex-row justify-between items-start sm:items-center gap-4 mb-6">
            <div class="flex items-center gap-3">
                <input type="text" id="comments-search" placeholder="搜索评论内容..." value="${commentsFilter.keyword}"
                    onchange="commentsFilter.keyword=this.value;commentsCurrentPage=1;navigate('comments')"
                    onkeydown="if(event.key==='Enter'){this.blur()}"
                    class="border border-gray-200 rounded-lg px-3 py-2 text-sm w-48 focus:outline-none focus:ring-2 focus:ring-primary-500">
                <div class="custom-select" data-value="${commentsFilter.status}">
                    <div class="custom-select-trigger" onclick="toggleCustomSelect(this)">
                        <span>${commentsFilter.status === 'pending' ? '待审核' : commentsFilter.status === 'approved' ? '已通过' : commentsFilter.status === 'rejected' ? '已拒绝' : '全部状态'}</span>
                        <i class="fas fa-chevron-down"></i>
                    </div>
                    <div class="custom-select-options">
                        <div class="custom-select-option ${commentsFilter.status === '' ? 'selected' : ''}" onclick="commentsFilter.status='';commentsCurrentPage=1;navigate('comments')">全部状态</div>
                        <div class="custom-select-option ${commentsFilter.status === 'pending' ? 'selected' : ''}" onclick="commentsFilter.status='pending';commentsCurrentPage=1;navigate('comments')">待审核</div>
                        <div class="custom-select-option ${commentsFilter.status === 'approved' ? 'selected' : ''}" onclick="commentsFilter.status='approved';commentsCurrentPage=1;navigate('comments')">已通过</div>
                        <div class="custom-select-option ${commentsFilter.status === 'rejected' ? 'selected' : ''}" onclick="commentsFilter.status='rejected';commentsCurrentPage=1;navigate('comments')">已拒绝</div>
                    </div>
                </div>
                <button onclick="resetCommentsFilter()" class="px-3 py-2 border border-gray-200 rounded-lg text-sm text-gray-600 hover:bg-gray-50 transition">
                    <i class="fas fa-redo mr-1"></i>重置筛选
                </button>
                <span class="text-gray-500 text-sm">共 ${filteredComments.length} 条</span>
            </div>
            <!-- Batch actions -->
            <div id="batch-actions" class="hidden flex items-center gap-2">
                <span class="text-sm text-gray-500" id="batch-count">已选 0 条</span>
                <button onclick="handleBatchApprove()" class="px-3 py-1.5 text-sm bg-green-500 text-white rounded-lg hover:bg-green-600 transition-colors"><i class="fas fa-check mr-1"></i>批量通过</button>
                <button onclick="handleBatchReject()" class="px-3 py-1.5 text-sm bg-yellow-500 text-white rounded-lg hover:bg-yellow-600 transition-colors"><i class="fas fa-ban mr-1"></i>批量拒绝</button>
                <button onclick="handleBatchDeleteComments()" class="px-3 py-1.5 text-sm bg-red-500 text-white rounded-lg hover:bg-red-600 transition-colors"><i class="fas fa-trash mr-1"></i>批量删除</button>
            </div>
        </div>
        <div class="bg-white rounded-xl shadow-sm overflow-hidden">
            <table class="w-full">
                <thead class="bg-gray-50"><tr>
                    <th class="px-4 py-3 text-left"><input type="checkbox" id="select-all-comments" onchange="toggleAllComments(this)" class="rounded border-gray-300 text-primary-600" aria-label="全选"></th>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">内容</th>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">用户</th>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">状态</th>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">时间</th>
                    <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">操作</th>
                </tr></thead>
                <tbody class="divide-y divide-gray-100">
                    ${paginatedComments.length === 0 ? `
                    <tr><td colspan="6" class="px-6 py-12 text-center text-gray-400"><i class="fas fa-inbox text-3xl mb-2"></i><p>暂无数据</p></td></tr>` :
                    paginatedComments.map((c, i) => `
                    <tr class="hover:bg-gray-50 ${i % 2 === 1 ? 'bg-gray-50/50' : ''}">
                        <td class="px-4 py-4"><input type="checkbox" class="comment-checkbox rounded border-gray-300 text-primary-600" value="${c.id}" onchange="updateBatchUI()" aria-label="选择评论 ${c.id}"></td>
                        <td class="px-6 py-4 text-sm text-gray-900 max-w-xs truncate">${escapeHtml(c.content)}</td>
                        <td class="px-6 py-4 text-sm text-gray-500">${escapeHtml(c.user.username)}</td>
                        <td class="px-6 py-4"><span class="${c.status === 'approved' ? 'bg-green-50 text-green-700' : c.status === 'rejected' ? 'bg-red-50 text-red-700' : 'bg-yellow-50 text-yellow-700'} text-xs px-2 py-1 rounded-full">${c.status === 'approved' ? '已通过' : c.status === 'rejected' ? '已拒绝' : '待审核'}</span></td>
                        <td class="px-6 py-4 text-sm text-gray-500">${new Date(c.created_at).toLocaleDateString()}</td>
                        <td class="px-6 py-4"><div class="flex gap-3">
                            ${c.status !== 'approved' ? `<button onclick="approveComment(${c.id})" class="text-green-500 hover:text-green-600 text-sm" title="通过"><i class="fas fa-check"></i></button>` : ''}
                            ${c.status !== 'rejected' ? `<button onclick="rejectComment(${c.id})" class="text-yellow-500 hover:text-yellow-600 text-sm" title="拒绝"><i class="fas fa-ban"></i></button>` : ''}
                            <button onclick="deleteComment(${c.id})" class="text-red-500 hover:text-red-600 text-sm" title="删除"><i class="fas fa-trash"></i></button>
                        </div></td>
                    </tr>`).join('')}
                </tbody>
            </table>
            <div class="px-6 py-4 border-t border-gray-100 flex items-center justify-between">
                <span class="text-sm text-gray-500">第 ${commentsCurrentPage} / ${totalPages} 页，共 ${filteredComments.length} 条</span>
                <div class="flex gap-2">
                    <button onclick="commentsCurrentPage=Math.max(1,commentsCurrentPage-1);navigate('comments')"
                        class="px-3 py-1.5 text-sm border border-gray-200 rounded-lg hover:bg-gray-50 disabled:opacity-50 disabled:cursor-not-allowed" ${commentsCurrentPage === 1 ? 'disabled' : ''}>上一页</button>
                    <button onclick="commentsCurrentPage=Math.min(${totalPages},commentsCurrentPage+1);navigate('comments')"
                        class="px-3 py-1.5 text-sm border border-gray-200 rounded-lg hover:bg-gray-50 disabled:opacity-50 disabled:cursor-not-allowed" ${commentsCurrentPage === totalPages ? 'disabled' : ''}>下一页</button>
                </div>
            </div>
        </div>`;
    } catch (e) { return '<p class="text-red-500">加载失败</p>'; }
}

// Batch selection helpers
function toggleAllComments(el) {
    document.querySelectorAll('.comment-checkbox').forEach(cb => { cb.checked = el.checked; });
    updateBatchUI();
}

function getSelectedCommentIds() {
    return Array.from(document.querySelectorAll('.comment-checkbox:checked')).map(cb => parseInt(cb.value));
}

function updateBatchUI() {
    const ids = getSelectedCommentIds();
    const batchActions = document.getElementById('batch-actions');
    const batchCount = document.getElementById('batch-count');
    if (batchActions) {
        batchActions.classList.toggle('hidden', ids.length === 0);
    }
    if (batchCount) {
        batchCount.textContent = `已选 ${ids.length} 条`;
    }
}

async function handleBatchApprove() {
    const ids = getSelectedCommentIds();
    if (ids.length === 0) return;
    const ok = await showConfirm(`确定批量通过 ${ids.length} 条评论？`, '批量审核');
    if (!ok) return;
    const result = await batchApproveComments(ids);
    apiCacheInvalidate('/admin/comments');
    showToast(`成功通过 ${result.succeeded} 条${result.failed > 0 ? `，失败 ${result.failed} 条` : ''}`);
    navigate('comments');
}

async function handleBatchReject() {
    const ids = getSelectedCommentIds();
    if (ids.length === 0) return;
    const ok = await showConfirm(`确定批量拒绝 ${ids.length} 条评论？`, '批量拒绝');
    if (!ok) return;
    const result = await batchRejectComments(ids);
    apiCacheInvalidate('/admin/comments');
    showToast(`成功拒绝 ${result.succeeded} 条${result.failed > 0 ? `，失败 ${result.failed} 条` : ''}`);
    navigate('comments');
}

async function handleBatchDeleteComments() {
    const ids = getSelectedCommentIds();
    if (ids.length === 0) return;
    const ok = await showConfirm(`确定批量删除 ${ids.length} 条评论？此操作不可恢复。`, '批量删除');
    if (!ok) return;
    const result = await batchDelete('/comments', ids);
    apiCacheInvalidate('/admin/comments');
    showToast(`成功删除 ${result.succeeded} 条${result.failed > 0 ? `，失败 ${result.failed} 条` : ''}`);
    navigate('comments');
}

async function approveComment(id) {
    const result = await apiPut(`/comments/${id}/approve`, {});
    if (result.ok) { apiCacheInvalidate('/admin/comments'); showToast('评论已通过'); navigate('comments'); }
    else showToast(result.data.message || '操作失败', 'error');
}
async function rejectComment(id) {
    const result = await apiPut(`/comments/${id}/reject`, {});
    if (result.ok) { apiCacheInvalidate('/admin/comments'); showToast('评论已拒绝'); navigate('comments'); }
    else showToast(result.data.message || '操作失败', 'error');
}
async function deleteComment(id) {
    const ok = await showConfirm('确定删除此评论？', '删除评论');
    if (!ok) return;
    const result = await apiDelete(`/comments/${id}`);
    if (result.ok) { apiCacheInvalidate('/admin/comments'); showToast('评论删除成功'); navigate('comments'); }
    else showToast(result.data.message || '删除失败', 'error');
}

function resetCommentsFilter() {
    commentsFilter = { status: '', keyword: '' };
    commentsCurrentPage = 1;
    navigate('comments');
}

// ===== Settings Page =====
const configLabels = { 'site_name': '站点名称', 'site_description': '站点描述', 'site_keywords': '站点关键词', 'allow_registration': '允许注册 (true/false)', 'comments_need_approval': '评论需审核 (true/false)' };

async function renderSettings() {
    try {
        const configs = await apiGetCached('/admin/configs');
        return `
        <div class="w-full">
            <form id="settings-form" class="bg-white rounded-xl shadow-sm p-6 space-y-6">
                <h3 class="font-bold text-gray-900 text-lg">站点配置</h3>
                <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
                    ${configs.map(c => `
                    <div><label class="block text-sm font-medium text-gray-700 mb-1">${configLabels[c.key] || c.key}</label>
                        <input type="text" name="${escapeHtml(c.key)}" value="${escapeHtml(c.value)}" class="w-full border border-gray-200 rounded-lg px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-primary-500">
                    </div>`).join('')}
                </div>
                <div class="pt-4 border-t border-gray-100">
                    <button type="submit" class="bg-primary-600 text-white px-6 py-2.5 rounded-lg text-sm font-medium hover:bg-primary-700"><i class="fas fa-save mr-1"></i>保存设置</button>
                </div>
            </form>
        </div>`;
    } catch (e) { return '<p class="text-red-500">加载失败</p>'; }
}

// ===== Settings Form Submit Handler =====
async function handleSettingsSubmit(e) {
    e.preventDefault();
    const form = e.target;
    const inputs = form.querySelectorAll('input[name]');
    const configs = Array.from(inputs).map(input => ({
        key: input.name,
        value: input.value
    }));

    const btn = form.querySelector('button[type="submit"]');
    if (btn) setButtonLoading(btn, true);

    try {
        for (const config of configs) {
            await apiPut(`/admin/configs/${config.key}`, { value: config.value });
        }
        apiCacheInvalidate('/admin/configs');
        showToast('设置保存成功');
    } catch (err) {
        showToast(err.message || '保存失败', 'error');
    } finally {
        if (btn) setButtonLoading(btn, false, '<i class="fas fa-save mr-1"></i>保存设置');
    }
}

// ===== Category Form Submit Handler (fallback) =====
async function handleCategorySubmit(e) {
    e.preventDefault();
    const submitBtn = e.target?.querySelector('button[type="submit"]');
    const catId = document.getElementById('category-id')?.value;
    const catName = document.getElementById('category-name')?.value?.trim();
    const catDesc = document.getElementById('category-desc')?.value;

    if (!catName) {
        showToast('请输入分类名称', 'error');
        return;
    }

    if (submitBtn) {
        submitBtn.disabled = true;
        submitBtn.innerHTML = '<i class="fas fa-spinner fa-spin mr-1"></i>保存中...';
    }

    try {
        const body = {
            name: catName,
            description: catDesc || null
        };
        const result = catId ? await apiPut(`/categories/${catId}`, body) : await apiPost('/categories', body);
        if (result.ok) {
            apiCacheInvalidate('/categories');
            showToast(catId ? '分类更新成功' : '分类创建成功');
            closeCategoryModal();
            navigate('categories');
        } else {
            showToast(result.data.message || '操作失败', 'error');
        }
    } catch (err) {
        showToast('网络错误，请重试', 'error');
    } finally {
        if (submitBtn) {
            submitBtn.disabled = false;
            submitBtn.innerHTML = '保存';
        }
    }
}
