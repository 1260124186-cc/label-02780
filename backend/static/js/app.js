// RustBlog Frontend JavaScript
// 功能：Toast 通知、确认弹窗、图片懒加载（模糊占位）、搜索实时建议、返回顶部、
//       移动端菜单、卡片入场动画、时间格式化、暗色模式、链接预取、scroll 节流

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

// ===== HTML Escape (XSS prevention) =====
function escapeHtml(text) {
    const div = document.createElement('div');
    div.textContent = text;
    return div.innerHTML;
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
        const cancelBtn = modal.querySelector('button');
        if (cancelBtn) cancelBtn.focus();
    });
}

function closeConfirmModal(result) {
    const modal = document.getElementById('confirm-modal');
    if (modal) modal.classList.add('hidden');
    if (_confirmResolve) {
        _confirmResolve(result);
        _confirmResolve = null;
    }
}

document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape' && _confirmResolve) closeConfirmModal(false);
});

// ===== Logout =====
function handleLogout() {
    showConfirm('确定要退出登录吗？', '退出登录').then(ok => {
        if (!ok) return;
        fetch('/api/auth/logout', {
            method: 'POST',
            headers: {
                'Authorization': `Bearer ${localStorage.getItem('token')}`,
                'Content-Type': 'application/json'
            }
        }).finally(() => {
            localStorage.removeItem('token');
            localStorage.removeItem('user');
            window.location.href = '/login';
        });
    });
}

// ===== Front User Dropdown =====
function toggleFrontUserDropdown() {
    const menu = document.getElementById('front-user-dropdown-menu');
    if (menu) menu.classList.toggle('hidden');
}

document.addEventListener('click', (e) => {
    const dropdown = document.getElementById('front-user-dropdown');
    const menu = document.getElementById('front-user-dropdown-menu');
    if (dropdown && menu && !dropdown.contains(e.target)) {
        menu.classList.add('hidden');
    }
});

// ===== Relative Time Formatting =====
function formatRelativeTime(dateStr) {
    const date = new Date(dateStr);
    const now = new Date();
    const diffMs = now - date;
    const diffSec = Math.floor(diffMs / 1000);
    const diffMin = Math.floor(diffSec / 60);
    const diffHour = Math.floor(diffMin / 60);
    const diffDay = Math.floor(diffHour / 24);

    if (diffSec < 60) return '刚刚';
    if (diffMin < 60) return `${diffMin} 分钟前`;
    if (diffHour < 24) return `${diffHour} 小时前`;
    if (diffDay < 7) return `${diffDay} 天前`;
    if (diffDay < 30) return `${Math.floor(diffDay / 7)} 周前`;
    return date.toLocaleDateString('zh-CN', { year: 'numeric', month: '2-digit', day: '2-digit' });
}

// ===== Debounce & Throttle =====
function debounce(fn, delay = 300) {
    let timer;
    return function (...args) {
        clearTimeout(timer);
        timer = setTimeout(() => fn.apply(this, args), delay);
    };
}

function throttle(fn, limit = 100) {
    let waiting = false;
    return function (...args) {
        if (!waiting) {
            fn.apply(this, args);
            waiting = true;
            setTimeout(() => { waiting = false; }, limit);
        }
    };
}

// ===== Image Lazy Loading with Blur-Up Placeholder =====
function initLazyImages() {
    if ('IntersectionObserver' in window) {
        const observer = new IntersectionObserver((entries) => {
            entries.forEach(entry => {
                if (entry.isIntersecting) {
                    const img = entry.target;
                    if (img.dataset.src) {
                        const tempImg = new Image();
                        tempImg.onload = () => {
                            img.src = img.dataset.src;
                            img.removeAttribute('data-src');
                            img.classList.remove('img-blur-placeholder');
                            img.classList.add('img-loaded');
                        };
                        tempImg.src = img.dataset.src;
                    }
                    observer.unobserve(img);
                }
            });
        }, { rootMargin: '300px' });

        document.querySelectorAll('img[data-src]').forEach(img => {
            img.classList.add('img-blur-placeholder');
            observer.observe(img);
        });
    } else {
        document.querySelectorAll('img[data-src]').forEach(img => {
            img.src = img.dataset.src;
            img.removeAttribute('data-src');
        });
    }
}

// ===== Card Entrance Animation =====
function initCardAnimations() {
    if ('IntersectionObserver' in window) {
        const observer = new IntersectionObserver((entries) => {
            entries.forEach((entry, index) => {
                if (entry.isIntersecting) {
                    setTimeout(() => entry.target.classList.add('visible'), index * 80);
                    observer.unobserve(entry.target);
                }
            });
        }, { threshold: 0.1 });
        document.querySelectorAll('.card-animate').forEach(card => observer.observe(card));
    } else {
        document.querySelectorAll('.card-animate').forEach(card => card.classList.add('visible'));
    }
}

// ===== Back to Top (throttled scroll) =====
function initBackToTop() {
    const btn = document.getElementById('back-to-top');
    if (!btn) return;

    const toggleVisibility = throttle(() => {
        const show = window.scrollY > 400;
        btn.classList.toggle('opacity-0', !show);
        btn.classList.toggle('pointer-events-none', !show);
        btn.classList.toggle('opacity-100', show);
        btn.classList.toggle('pointer-events-auto', show);
    }, 150);

    window.addEventListener('scroll', toggleVisibility, { passive: true });
    btn.addEventListener('click', () => window.scrollTo({ top: 0, behavior: 'smooth' }));
}

// ===== Mobile Menu Toggle =====
function initMobileMenu() {
    const btn = document.getElementById('mobile-menu-btn');
    const menu = document.getElementById('mobile-menu');
    if (!btn || !menu) return;

    btn.addEventListener('click', () => {
        const isOpen = !menu.classList.contains('hidden');
        menu.classList.toggle('hidden');
        btn.setAttribute('aria-expanded', !isOpen);
        const icon = btn.querySelector('i');
        if (icon) { icon.classList.toggle('fa-bars'); icon.classList.toggle('fa-times'); }
    });

    document.addEventListener('click', (e) => {
        if (!btn.contains(e.target) && !menu.contains(e.target)) {
            menu.classList.add('hidden');
            btn.setAttribute('aria-expanded', 'false');
            const icon = btn.querySelector('i');
            if (icon) { icon.classList.remove('fa-times'); icon.classList.add('fa-bars'); }
        }
    });
}

// ===== Dark Mode Toggle =====
function initDarkMode() {
    const toggle = document.getElementById('theme-toggle');
    if (!toggle) return;

    const updateIcons = () => {
        const isDark = document.documentElement.classList.contains('dark');
        toggle.querySelectorAll('i').forEach(i => {
            if (i.classList.contains('fa-moon')) i.style.display = isDark ? 'none' : 'inline';
            else if (i.classList.contains('fa-sun')) i.style.display = isDark ? 'inline' : 'none';
        });
    };

    toggle.addEventListener('click', () => {
        const isDark = document.documentElement.classList.toggle('dark');
        localStorage.setItem('theme', isDark ? 'dark' : 'light');
        updateIcons();
    });

    updateIcons();

    // Listen for system theme changes when no manual preference
    window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', (e) => {
        if (!localStorage.getItem('theme')) {
            document.documentElement.classList.toggle('dark', e.matches);
            updateIcons();
        }
    });
}

// ===== Search with Live Suggestions =====
function initSearchSuggestions() {
    const searchInput = document.querySelector('input[name="search"]');
    if (!searchInput) return;

    const form = searchInput.closest('form');
    if (!form) return;

    // Create suggestions dropdown
    let suggestionsEl = document.getElementById('search-suggestions');
    if (!suggestionsEl) {
        suggestionsEl = document.createElement('div');
        suggestionsEl.id = 'search-suggestions';
        suggestionsEl.className = 'absolute top-full left-0 right-0 mt-1 bg-white dark:bg-gray-800 rounded-lg shadow-lg border border-gray-200 dark:border-gray-700 z-50 hidden max-h-64 overflow-y-auto';
        suggestionsEl.setAttribute('role', 'listbox');
        suggestionsEl.setAttribute('aria-label', '搜索建议');
        const wrapper = searchInput.closest('.relative') || searchInput.parentElement;
        if (wrapper) {
            wrapper.style.position = 'relative';
            wrapper.appendChild(suggestionsEl);
        }
    }

    let abortCtrl = null;

    const fetchSuggestions = debounce(async (query) => {
        if (query.length < 2) { suggestionsEl.classList.add('hidden'); return; }
        if (abortCtrl) abortCtrl.abort();
        abortCtrl = new AbortController();

        try {
            const res = await fetch(`/api/posts/search?q=${encodeURIComponent(query)}&limit=5`, { signal: abortCtrl.signal });
            if (!res.ok) { suggestionsEl.classList.add('hidden'); return; }
            const data = await res.json();
            const posts = data.posts || data || [];

            if (posts.length === 0) {
                suggestionsEl.innerHTML = '<div class="px-4 py-3 text-sm text-gray-400">未找到相关文章</div>';
            } else {
                suggestionsEl.innerHTML = posts.map(p => `
                    <a href="/post/${escapeHtml(p.slug || '')}" class="block px-4 py-3 text-sm hover:bg-gray-50 dark:hover:bg-gray-700 transition-colors border-b border-gray-50 dark:border-gray-700 last:border-0" role="option">
                        <div class="font-medium text-gray-900 dark:text-gray-100">${escapeHtml(p.title)}</div>
                        ${p.excerpt ? `<div class="text-gray-500 text-xs mt-1 line-clamp-1">${escapeHtml(p.excerpt)}</div>` : ''}
                    </a>`).join('');
            }
            suggestionsEl.classList.remove('hidden');
        } catch (e) {
            if (e.name !== 'AbortError') suggestionsEl.classList.add('hidden');
        }
    }, 250);

    searchInput.addEventListener('input', () => fetchSuggestions(searchInput.value.trim()));
    searchInput.addEventListener('focus', () => {
        if (searchInput.value.trim().length >= 2) fetchSuggestions(searchInput.value.trim());
    });
    document.addEventListener('click', (e) => {
        if (!searchInput.contains(e.target) && !suggestionsEl.contains(e.target)) suggestionsEl.classList.add('hidden');
    });
    searchInput.addEventListener('keydown', (e) => {
        if (e.key === 'Escape') suggestionsEl.classList.add('hidden');
        if (e.key === 'Enter') { suggestionsEl.classList.add('hidden'); form.submit(); }
    });
}

// ===== Reading Progress Bar (throttled) =====
function initReadingProgress() {
    const progressBar = document.querySelector('.reading-progress');
    if (!progressBar) return;

    const updateProgress = throttle(() => {
        const scrollTop = window.scrollY;
        const docHeight = document.documentElement.scrollHeight - window.innerHeight;
        const progress = docHeight > 0 ? (scrollTop / docHeight) * 100 : 0;
        progressBar.style.width = `${Math.min(progress, 100)}%`;
    }, 50);

    window.addEventListener('scroll', updateProgress, { passive: true });
    updateProgress();
}

// ===== Table of Contents Generator =====
function initTableOfContents() {
    const article = document.querySelector('.prose');
    const tocContainer = document.getElementById('toc-list');
    if (!article || !tocContainer) return;

    const headings = article.querySelectorAll('h2, h3');
    if (headings.length < 3) {
        const tocWrapper = tocContainer.closest('.toc-wrapper');
        if (tocWrapper) tocWrapper.style.display = 'none';
        return;
    }

    headings.forEach((heading, index) => {
        const id = `heading-${index}`;
        heading.id = id;
        const link = document.createElement('a');
        link.href = `#${id}`;
        link.className = `toc-link ${heading.tagName === 'H3' ? 'toc-h3' : ''}`;
        link.textContent = heading.textContent;
        link.addEventListener('click', (e) => {
            e.preventDefault();
            heading.scrollIntoView({ behavior: 'smooth', block: 'start' });
        });
        tocContainer.appendChild(link);
    });

    const tocLinks = tocContainer.querySelectorAll('.toc-link');
    const observer = new IntersectionObserver((entries) => {
        entries.forEach(entry => {
            if (entry.isIntersecting) {
                const id = entry.target.id;
                tocLinks.forEach(link => link.classList.toggle('active', link.getAttribute('href') === `#${id}`));
            }
        });
    }, { rootMargin: '-80px 0px -80% 0px' });
    headings.forEach(h => observer.observe(h));
}

// ===== Password Strength Checker =====
function checkPasswordStrength(password) {
    let score = 0;
    let warnings = [];

    if (password.length >= 8) score++;
    if (password.length >= 12) score++;
    if (/[A-Z]/.test(password)) score++;
    if (/[0-9]/.test(password)) score++;
    if (/[^A-Za-z0-9]/.test(password)) score++;

    // 与后端一致：检测常见弱密码模式
    const lower = password.toLowerCase();
    const weakPatterns = [
        'password', '123456', 'qwerty', 'abc123', 'admin',
        'letmein', 'welcome', 'monkey', 'dragon', 'master',
        '111111', '000000', 'passw0rd'
    ];
    for (const pattern of weakPatterns) {
        if (lower.includes(pattern)) {
            score = Math.min(score, 1);
            warnings.push(`不能包含常见弱密码模式 "${pattern}"`);
            break;
        }
    }

    // 与后端一致：检测连续相同字符
    for (let i = 0; i < password.length - 2; i++) {
        if (password[i] === password[i + 1] && password[i + 1] === password[i + 2]) {
            score = Math.min(score, 1);
            warnings.push('不能包含三个或以上连续相同字符');
            break;
        }
    }

    let result;
    if (score <= 1) result = { level: 'weak', label: '弱', class: 'weak' };
    else if (score <= 2) result = { level: 'fair', label: '一般', class: 'fair' };
    else if (score <= 3) result = { level: 'good', label: '良好', class: 'good' };
    else result = { level: 'strong', label: '强', class: 'strong' };

    result.warnings = warnings;
    return result;
}

// ===== Link Prefetch on Hover =====
function initLinkPrefetch() {
    const prefetched = new Set();

    const prefetchUrl = (url) => {
        if (prefetched.has(url) || url.startsWith('/api/') || url.startsWith('#')) return;
        prefetched.add(url);
        const link = document.createElement('link');
        link.rel = 'prefetch';
        link.href = url;
        link.as = 'document';
        document.head.appendChild(link);
    };

    // Prefetch on hover with delay to avoid accidental triggers
    document.addEventListener('mouseover', (e) => {
        const anchor = e.target.closest('a[href]');
        if (!anchor) return;
        const href = anchor.getAttribute('href');
        if (!href || !href.startsWith('/') || href.startsWith('/api/') || href.startsWith('/admin/')) return;
        anchor._prefetchTimer = setTimeout(() => prefetchUrl(href), 100);
    });
    document.addEventListener('mouseout', (e) => {
        const anchor = e.target.closest('a[href]');
        if (anchor && anchor._prefetchTimer) clearTimeout(anchor._prefetchTimer);
    });

    // Prefetch visible article links via IntersectionObserver
    if ('IntersectionObserver' in window) {
        const observer = new IntersectionObserver((entries) => {
            entries.forEach(entry => {
                if (entry.isIntersecting) {
                    const href = entry.target.getAttribute('href');
                    if (href && href.startsWith('/post/')) prefetchUrl(href);
                    observer.unobserve(entry.target);
                }
            });
        }, { rootMargin: '200px' });
        document.querySelectorAll('article a[href^="/post/"]').forEach(a => observer.observe(a));
    }
}

// ===== Estimated Reading Time =====
function initReadingTime() {
    const article = document.querySelector('.prose');
    const readingTimeEl = document.getElementById('reading-time');
    if (!article || !readingTimeEl) return;

    const text = article.textContent || '';
    const chineseChars = (text.match(/[\u4e00-\u9fff]/g) || []).length;
    const englishWords = text.replace(/[\u4e00-\u9fff]/g, '').split(/\s+/).filter(Boolean).length;
    const minutes = Math.max(1, Math.ceil(chineseChars / 400 + englishWords / 200));
    readingTimeEl.textContent = `约 ${minutes} 分钟阅读`;
}

// ===== Initialize on DOM Ready =====
document.addEventListener('DOMContentLoaded', () => {
    initLazyImages();
    initCardAnimations();
    initBackToTop();
    initMobileMenu();
    initDarkMode();
    initSearchSuggestions();
    initReadingProgress();
    initTableOfContents();
    initLinkPrefetch();
    initReadingTime();

    // Check auth status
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

    // Format relative times
    document.querySelectorAll('[data-time]').forEach(el => {
        el.textContent = formatRelativeTime(el.dataset.time);
        el.title = new Date(el.dataset.time).toLocaleString('zh-CN');
    });
});
