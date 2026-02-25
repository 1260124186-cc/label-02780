# RustBlog - Rust 全栈博客系统

## How to Run

```bash
# 克隆项目后，一键启动所有服务
docker compose up --build -d

# 查看服务状态
docker compose ps

# 停止服务
docker compose down

# 查看日志
docker compose logs -f
```

## Services

| 服务 | 地址 |
|------|------|
| 博客前台 | http://localhost:8081 |
| 管理后台 | http://localhost:8081/admin/ |
| 管理后台登录 | http://localhost:8081/admin/login.html |

## 测试账号

| 角色 | 用户名 | 密码 |
|------|--------|------|
| 管理员 | admin | admin123 |
| 普通用户 | zhangsan | admin123 |
| 普通用户 | lisi | admin123 |

## 题目内容

使用Rust编程语言开发一个功能完整的博客系统，需包含以下核心功能模块，并满足相应的技术要求：

1. 用户认证模块：
- 实现用户注册功能，包括用户名、邮箱、密码的验证与存储，需支持密码加密存储
- 开发安全的登录功能，支持JWT或Session认证机制，包含记住登录状态选项
- 实现用户权限管理系统，区分普通用户与管理员角色

2. 管理员功能模块：
- 开发用户管理界面，支持查看、编辑、禁用用户账号
- 实现系统配置管理功能，包括网站基本信息设置、安全参数配置等
- 提供数据统计与分析功能，展示博客访问量、文章发布量等关键指标

3. 文章管理模块：
- 实现文章的创建、编辑、发布、删除功能，支持Markdown格式编辑
- 开发文章分类与标签管理系统，支持多标签关联
- 提供文章搜索功能，支持标题、内容、标签等多维度搜索
- 实现文章评论功能，支持评论的发布、审核与管理

技术要求：
- 后端框架推荐使用Actix-web或Rocket
- 数据库可选用PostgreSQL或MySQL，使用Diesel ORM进行数据操作
- 实现RESTful API设计风格，确保接口的可扩展性与可维护性
- 添加完善的错误处理机制与日志记录功能
- 实现数据验证与输入过滤，防止SQL注入、XSS等安全漏洞
- 编写单元测试与集成测试，确保代码质量与功能稳定性

系统架构应采用分层设计，至少包含控制器层、服务层、数据访问层，确保代码结构清晰、职责分明。

---

基于 Rust + Actix-web + Diesel + PostgreSQL 构建的全栈博客系统，包含博客前台（SSR）和管理后台（SPA）。

## 技术栈

| 层级 | 技术 |
|------|------|
| 后端框架 | Actix-web 4 |
| ORM | Diesel 2 (PostgreSQL) |
| 模板引擎 | Tera（博客前台 SSR） |
| 认证 | JWT (jsonwebtoken) + bcrypt 密码加密 |
| 安全 | CORS、CSRF 防护、请求频率限制、安全响应头、密码强度校验、XSS 防护 |
| Markdown | pulldown-cmark + ammonia（HTML 消毒） |
| 管理后台 | 原生 HTML/JS + Tailwind CSS（SPA） |
| 反向代理 | Nginx |
| 容器化 | Docker + Docker Compose |
| 数据库 | PostgreSQL 15 |
| 缓存 | 内存 TTL 缓存（分类/标签/统计） |
| 日志 | tracing + tracing-subscriber + tracing-actix-web |

## 项目结构

```
label-02780/
├── docker-compose.yml              # Docker 编排配置
├── docs/
│   └── project_design.md           # 项目设计文档
├── backend/                        # Rust 后端
│   ├── Cargo.toml                  # Rust 依赖配置
│   ├── Dockerfile                  # 后端 Docker 构建
│   ├── diesel.toml                 # Diesel ORM 配置
│   ├── .env.example                # 环境变量示例
│   ├── migrations/
│   │   ├── 2024-01-01-000000_create_tables/
│   │   │   ├── up.sql              # 建表 + 初始数据
│   │   │   └── down.sql            # 回滚脚本
│   │   └── 2024-01-02-000000_add_performance_indexes/
│   │       ├── up.sql              # 性能索引（复合索引、GIN 全文搜索）
│   │       └── down.sql
│   ├── src/
│   │   ├── main.rs                 # 入口：服务启动 & 中间件 & 路由注册
│   │   ├── lib.rs                  # 库入口
│   │   ├── config.rs               # 环境变量配置（含安全参数）
│   │   ├── db.rs                   # 数据库连接池（可配置参数）
│   │   ├── schema.rs               # Diesel schema
│   │   ├── errors.rs               # 统一错误处理（错误码 + 请求 ID + 详情）
│   │   ├── app_state.rs            # 统一应用状态（DB、缓存、事件总线、特性开关）
│   │   ├── routes.rs               # 模块化路由注册
│   │   ├── handlers/               # 请求处理器
│   │   │   ├── mod.rs
│   │   │   ├── auth_handler.rs     # 注册/登录/登出/当前用户
│   │   │   ├── user_handler.rs     # 用户列表/详情/编辑/启禁用
│   │   │   ├── post_handler.rs     # 文章 CRUD + 管理员列表
│   │   │   ├── category_handler.rs # 分类 CRUD
│   │   │   ├── tag_handler.rs      # 标签 CRUD
│   │   │   ├── comment_handler.rs  # 评论 CRUD + 审核
│   │   │   ├── admin_handler.rs    # 仪表盘统计/站点配置/评论管理
│   │   │   └── page_handler.rs     # 博客前台 SSR 页面
│   │   ├── models/                 # 数据模型 & 请求/响应结构
│   │   │   ├── mod.rs
│   │   │   ├── user.rs
│   │   │   ├── post.rs
│   │   │   ├── category.rs
│   │   │   ├── tag.rs
│   │   │   ├── comment.rs
│   │   │   └── site_config.rs
│   │   ├── services/               # 业务逻辑层
│   │   │   ├── mod.rs
│   │   │   ├── auth_service.rs
│   │   │   ├── user_service.rs
│   │   │   ├── post_service.rs     # N+1 查询优化、批量加载
│   │   │   ├── category_service.rs # 含缓存版本
│   │   │   ├── tag_service.rs      # 含缓存版本
│   │   │   ├── comment_service.rs  # N+1 查询优化
│   │   │   └── stats_service.rs    # SQL 合并优化
│   │   ├── middleware/
│   │   │   ├── mod.rs
│   │   │   ├── auth.rs             # JWT 认证中间件（含 jti 防重放）
│   │   │   ├── rate_limit.rs       # 全局请求频率限制
│   │   │   ├── login_guard.rs      # 登录频率限制（指数退避）
│   │   │   └── security_headers.rs # 安全响应头
│   │   ├── traits/                 # 抽象层（可扩展性）
│   │   │   ├── mod.rs
│   │   │   ├── repository.rs       # Repository 特征（CRUD 抽象）
│   │   │   ├── event_bus.rs        # 事件总线（发布-订阅模式）
│   │   │   └── response.rs         # 统一 API 响应 & 分页
│   │   └── utils/
│   │       ├── mod.rs
│   │       ├── markdown.rs         # Markdown 渲染 + 摘要生成
│   │       ├── password.rs         # 密码强度校验
│   │       └── cache.rs            # 通用内存 TTL 缓存
│   ├── templates/                  # Tera 模板（博客前台 SSR）
│   │   ├── base.html               # 基础布局（关键 CSS 内联、暗色模式、SEO）
│   │   ├── blog/
│   │   │   ├── index.html          # 首页（文章列表 + 分页预取）
│   │   │   ├── post.html           # 文章详情（阅读进度、目录、阅读时间）
│   │   │   └── search.html         # 搜索页
│   │   └── auth/
│   │       ├── login.html          # 登录页（密码可见切换）
│   │       └── register.html       # 注册页（密码强度指示器）
│   ├── static/                     # 前台静态资源
│   │   ├── css/style.css           # 样式（暗色模式、动画、模糊占位）
│   │   ├── js/app.js               # 前端 JS（暗色模式、搜索建议、链接预取）
│   │   └── sw.js                   # Service Worker（离线缓存）
│   └── tests/                      # 集成测试
│       ├── common/mod.rs
│       ├── auth_tests.rs
│       ├── post_tests.rs
│       ├── comment_tests.rs
│       ├── category_service_tests.rs
│       ├── user_service_tests.rs
│       ├── stats_service_tests.rs
│       ├── security_tests.rs
│       ├── performance_tests.rs
│       └── extensibility_tests.rs
└── frontend-admin/                 # 管理后台（SPA）
    ├── Dockerfile                  # Nginx Docker 构建
    ├── nginx.conf                  # Nginx 配置（反向代理 + 静态文件）
    └── public/
        ├── login.html              # 管理后台登录页
        ├── index.html              # 管理后台主页（SPA 入口）
        ├── css/style.css           # 自定义样式
        └── js/
            ├── api.js              # API 封装（重试、超时、客户端缓存、批量操作）
            ├── pages.js            # 各页面渲染逻辑（批量评论操作）
            └── app.js              # 路由 & 认证 & 页面事件绑定
```

## 数据库结构

| 表名 | 说明 |
|------|------|
| users | 用户表（用户名、邮箱、密码、角色、状态） |
| posts | 文章表（标题、slug、Markdown 内容、HTML 内容、分类、状态、浏览量） |
| categories | 分类表（名称、slug、描述） |
| tags | 标签表（名称、slug） |
| post_tags | 文章-标签关联表 |
| comments | 评论表（内容、文章、用户、父评论、审核状态） |
| site_configs | 站点配置表（键值对） |

性能索引：`idx_posts_status_created_at`（复合）、`idx_posts_title_trgm` / `idx_posts_content_trgm`（GIN 全文搜索）、`idx_comments_post_status`（复合）、`idx_post_tags_tag_id` 等。

## API 接口

### 认证

| 方法 | 路径 | 说明 |
|------|------|------|
| POST | /api/auth/register | 用户注册（含密码强度校验） |
| POST | /api/auth/login | 用户登录（频率限制 + 指数退避） |
| POST | /api/auth/logout | 退出登录 |
| GET | /api/auth/me | 获取当前用户信息 |

### 文章

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | /api/posts | 文章列表（支持分页、筛选） |
| GET | /api/posts/search | 搜索文章 |
| GET | /api/posts/{slug} | 按 slug 获取文章详情 |
| POST | /api/posts | 创建文章（需认证） |
| PUT | /api/posts/{id} | 更新文章（需认证） |
| DELETE | /api/posts/{id} | 删除文章（需认证） |

### 分类 & 标签

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | /api/categories | 分类列表 |
| POST | /api/categories | 创建分类（需管理员） |
| PUT | /api/categories/{id} | 更新分类（需管理员） |
| DELETE | /api/categories/{id} | 删除分类（需管理员） |
| GET | /api/tags | 标签列表 |
| POST | /api/tags | 创建标签（需管理员） |
| DELETE | /api/tags/{id} | 删除标签（需管理员） |

### 评论

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | /api/posts/{id}/comments | 获取文章评论 |
| POST | /api/posts/{id}/comments | 发表评论（需认证） |
| PUT | /api/comments/{id}/approve | 通过评论（需管理员） |
| PUT | /api/comments/{id}/reject | 拒绝评论（需管理员） |
| DELETE | /api/comments/{id} | 删除评论（需管理员） |

### 用户管理

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | /api/users | 用户列表 |
| GET | /api/users/{id} | 用户详情 |
| PUT | /api/users/profile | 更新个人资料 |
| PUT | /api/users/{id} | 更新用户信息 |
| PUT | /api/users/{id}/toggle | 启用/禁用用户 |

### 管理后台

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | /api/admin/stats | 仪表盘统计数据（缓存 60s） |
| GET | /api/admin/configs | 获取站点配置 |
| PUT | /api/admin/configs | 更新站点配置 |
| GET | /api/admin/posts | 文章列表（含草稿） |
| GET | /api/admin/posts/{id} | 按 ID 获取文章详情 |
| GET | /api/admin/comments | 全部评论列表 |

### 博客前台页面（SSR）

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | / | 博客首页 |
| GET | /post/{slug} | 文章详情页 |
| GET | /search | 搜索页 |
| GET | /login | 登录页 |
| GET | /register | 注册页 |

## 管理后台功能

- **仪表盘**：统计卡片（用户数、文章数、评论数、浏览量），最近文章列表
- **文章管理**：文章列表（搜索、状态筛选、分页）、新建/编辑文章（Markdown 编辑、分类选择、标签选择）、删除文章
- **分类管理**：分类列表（搜索、分页）、新建/编辑/删除分类（弹窗操作）
- **评论管理**：评论列表（搜索、状态筛选、分页）、通过/拒绝/删除评论、批量操作（全选、批量通过/拒绝/删除）
- **用户管理**：用户列表（搜索、角色筛选、分页）、启用/禁用用户
- **系统设置**：站点名称、描述、关键词、注册开关、评论审核开关

## 安全特性

| 特性 | 说明 |
|------|------|
| 密码加密 | bcrypt 哈希存储 |
| JWT 认证 | 含 jti 字段防重放攻击 |
| 请求频率限制 | 全局 IP 滑动窗口限流 |
| 登录防暴力破解 | 独立登录频率限制 + 指数退避 |
| 安全响应头 | X-Content-Type-Options、X-Frame-Options、CSP 等 |
| 密码强度校验 | 长度、大写、数字、特殊字符要求 |
| XSS 防护 | ammonia HTML 消毒（后端）+ escapeHtml（前端） |
| 输入验证 | validator crate 声明式校验 |
| CORS | 可配置允许来源 |
| Cookie 安全 | HttpOnly + SameSite=Lax + 可选 Secure |

## 性能优化

| 优化项 | 说明 |
|------|------|
| N+1 查询消除 | 文章列表/评论列表批量加载关联数据，查询数从 O(3N) 降至 O(5) |
| SQL 合并 | 仪表盘统计从 7 次查询合并为 2 次子查询 |
| 数据库索引 | 复合索引、GIN 三元组全文搜索索引 |
| 连接池优化 | 可配置 max_size、min_idle、超时参数 |
| 内存缓存 | 分类/标签/统计数据 TTL 缓存，写操作自动失效 |
| 关键 CSS 内联 | 首屏关键样式内联到 `<head>`，消除渲染阻塞 |
| JS defer 加载 | 脚本延迟加载，不阻塞 DOM 解析 |
| 资源异步加载 | Font Awesome 异步加载（media="print" onload） |
| CDN 预连接 | preconnect + dns-prefetch 减少 DNS/TLS 延迟 |
| Service Worker | 静态资源 Cache First、CDN Stale-While-Revalidate、HTML 离线回退 |
| 图片懒加载 | IntersectionObserver + blur-up 模糊占位效果 |
| 链接预取 | hover 延迟 prefetch + 可见文章链接自动预取 |
| 分页预取 | 首页自动 prefetch 下一页 HTML |
| scroll 节流 | 滚动事件 throttle 处理，减少主线程压力 |
| 客户端缓存 | 管理后台 API 响应 30s TTL 缓存，页面切换秒开 |
| Web Vitals | 内置 LCP/FID/CLS 采集，可对接分析后端 |

## 前端用户体验

| 特性 | 说明 |
|------|------|
| 暗色模式 | 手动切换 + 跟随系统偏好，无闪烁（同步检测） |
| 搜索实时建议 | 输入 2 字符后自动展示下拉建议，支持请求取消 |
| 阅读进度条 | 文章页顶部实时显示阅读进度 |
| 自动目录 | 文章页自动生成 TOC，滚动高亮当前章节 |
| 阅读时间估算 | 中英文混合算法自动计算 |
| 卡片入场动画 | IntersectionObserver 触发交错动画 |
| 骨架屏加载 | 管理后台页面切换时显示骨架屏 |
| 返回顶部 | 滚动超过 400px 显示，平滑滚动 |
| 移动端菜单 | 响应式汉堡菜单 |
| 密码可见切换 | 登录/注册页密码显示/隐藏 |
| 密码强度指示器 | 注册页实时密码强度反馈 |
| 批量操作 | 管理后台评论全选 + 批量通过/拒绝/删除 |
| 键盘快捷键 | 管理后台 Alt+1~6 快速导航 |
| 无障碍 | Skip to content、ARIA 属性、focus-visible、prefers-reduced-motion |

## 可扩展性设计

| 特性 | 说明 |
|------|------|
| Repository 特征 | 数据访问层抽象，支持替换存储实现 |
| 事件总线 | 发布-订阅模式，支持 UserRegistered、PostPublished 等事件 |
| 统一 API 响应 | ApiResponse / PaginatedResponse 标准化 |
| 模块化路由 | 路由注册集中管理，新功能无需修改 main.rs |
| 统一应用状态 | AppState 聚合 DB、缓存、事件总线、特性开关 |
| 特性开关 | FeatureFlags 支持运行时启用/禁用功能 |

## 架构说明

```
浏览器 → Nginx (8081)
           ├── /admin/*     → 管理后台静态文件 (SPA)
           ├── /api/*       → 反向代理 → Actix-web (8080) → PostgreSQL
           ├── /static/*    → 反向代理 → Actix-web 静态文件 + Service Worker 缓存
           └── /*           → 反向代理 → Actix-web SSR 页面
```

Nginx 作为统一入口，将管理后台静态文件、API 请求和博客前台 SSR 页面统一代理，对外只暴露 8081 端口。

## 环境变量

| 变量 | 说明 | 默认值 |
|------|------|--------|
| SERVER_HOST | 服务监听地址 | 0.0.0.0 |
| SERVER_PORT | 服务监听端口 | 8080 |
| DATABASE_URL | PostgreSQL 连接字符串 | - |
| JWT_SECRET | JWT 签名密钥 | - |
| JWT_EXPIRATION_HOURS | Token 过期时间（小时） | 24 |
| JWT_REMEMBER_ME_DAYS | 记住登录天数 | 7 |
| RUST_LOG | 日志级别 | rust_blog=info,actix_web=info |
| SITE_NAME | 站点名称 | RustBlog |
| SITE_URL | 站点 URL | http://localhost:8081 |
| CORS_ALLOWED_ORIGINS | CORS 允许来源（逗号分隔） | * |
| RATE_LIMIT_PER_MINUTE | 全局请求频率限制 | 60 |
| LOGIN_RATE_LIMIT_PER_MINUTE | 登录频率限制 | 5 |
| MAX_REQUEST_BODY_SIZE | 最大请求体大小（字节） | 2097152 |
| PASSWORD_MIN_LENGTH | 密码最小长度 | 8 |
| PASSWORD_REQUIRE_UPPERCASE | 密码要求大写字母 | true |
| PASSWORD_REQUIRE_DIGIT | 密码要求数字 | true |
| PASSWORD_REQUIRE_SPECIAL | 密码要求特殊字符 | false |
| SECURE_COOKIES | 启用 Secure Cookie | false |
| ENABLE_REGISTRATION | 启用用户注册 | true |
| ENABLE_COMMENTS | 启用评论功能 | true |

## 测试

```bash
cd backend

# 编译检查
cargo check

# 运行所有测试
cargo test

# 运行特定测试模块
cargo test --test security_tests
cargo test --test performance_tests
cargo test --test extensibility_tests
```

测试覆盖：认证流程、文章 CRUD、评论管理、分类服务、用户服务、统计服务、安全机制、性能优化、可扩展性架构。
