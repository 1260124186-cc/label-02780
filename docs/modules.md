# RustBlog 模块说明文档

## 1. 模块总览

```
src/
├── main.rs              # 应用入口，路由注册，服务器启动
├── config.rs            # 环境变量配置管理
├── db.rs                # 数据库连接池
├── schema.rs            # Diesel 自动生成的表结构映射
├── errors.rs            # 统一错误处理
├── middleware/           # 中间件
│   └── auth.rs          # JWT 认证工具
├── models/              # 数据模型与 DTO
│   ├── user.rs          # 用户相关模型
│   ├── post.rs          # 文章相关模型
│   ├── category.rs      # 分类模型
│   ├── tag.rs           # 标签模型
│   ├── comment.rs       # 评论模型
│   └── site_config.rs   # 站点配置模型
├── services/            # 业务逻辑层
│   ├── auth_service.rs  # 认证业务
│   ├── user_service.rs  # 用户管理业务
│   ├── post_service.rs  # 文章业务
│   ├── category_service.rs  # 分类业务
│   ├── tag_service.rs   # 标签业务
│   ├── comment_service.rs   # 评论业务
│   └── stats_service.rs # 统计分析业务
├── handlers/            # HTTP 控制器
│   ├── auth_handler.rs  # 认证接口
│   ├── user_handler.rs  # 用户管理接口
│   ├── post_handler.rs  # 文章接口
│   ├── category_handler.rs  # 分类接口
│   ├── tag_handler.rs   # 标签接口
│   ├── comment_handler.rs   # 评论接口
│   ├── admin_handler.rs # 管理后台接口
│   └── page_handler.rs  # SSR 页面渲染
└── utils/
    └── markdown.rs      # Markdown 渲染与摘要生成
```

---

## 2. 基础设施模块

### 2.1 config.rs — 配置管理

从环境变量加载应用配置，支持 `.env` 文件（通过 dotenv）。

| 配置项 | 环境变量 | 默认值 | 说明 |
|--------|---------|--------|------|
| `server_host` | `SERVER_HOST` | `127.0.0.1` | 监听地址 |
| `server_port` | `SERVER_PORT` | `8080` | 监听端口 |
| `database_url` | `DATABASE_URL` | 无（必填） | PostgreSQL 连接串 |
| `jwt_secret` | `JWT_SECRET` | 无（必填） | JWT 签名密钥 |
| `jwt_expiration_hours` | `JWT_EXPIRATION_HOURS` | `24` | Token 默认有效期（小时） |
| `jwt_remember_me_days` | `JWT_REMEMBER_ME_DAYS` | `7` | 记住我 Token 有效期（天） |
| `site_name` | `SITE_NAME` | `RustBlog` | 站点名称 |
| `site_url` | `SITE_URL` | `http://localhost:8080` | 站点 URL |

设计思路：`Config` 实现了 `Clone`，在 `main.rs` 中通过 `web::Data<Config>` 注入到 Actix-web 的应用状态中，所有 Handler 都可以通过依赖注入获取。

### 2.2 db.rs — 数据库连接池

使用 `r2d2` 连接池管理 PostgreSQL 连接：

```rust
pub type DbPool = r2d2::Pool<ConnectionManager<PgConnection>>;
```

- 最大连接数：10
- 连接池通过 `web::Data<DbPool>` 注入到 Handler
- 每次请求通过 `pool.get()` 获取连接，请求结束自动归还

### 2.3 errors.rs — 统一错误处理

核心设计：`AppError` 枚举 + `ResponseError` trait 实现。

错误转换链：
```
第三方错误 → From<T> for AppError → ResponseError::error_response() → HTTP 响应
```

支持的自动转换：
- `diesel::result::Error` → 根据错误类型映射（NotFound → 404, UniqueViolation → 409）
- `r2d2::Error` → 500 数据库连接错误
- `bcrypt::BcryptError` → 500 密码加密错误
- `jsonwebtoken::Error` → 401 令牌无效

`AppResult<T>` 类型别名简化了所有 Service 和 Handler 的返回类型。

---

## 3. 中间件模块

### 3.1 middleware/auth.rs — JWT 认证

提供 JWT Token 的创建、验证和提取功能。

核心函数：

| 函数 | 签名 | 说明 |
|------|------|------|
| `create_token` | `(user_id, username, role, secret, hours) → Result<String>` | 创建 JWT Token |
| `validate_token` | `(token, secret) → Result<Claims>` | 验证并解析 Token |
| `extract_token` | `(ServiceRequest) → Option<String>` | 从请求中提取 Token |
| `is_admin` | `(Claims) → bool` | 检查是否为管理员 |

Token 提取策略（按优先级）：
1. `Authorization: Bearer <token>` 请求头
2. `Cookie: token=<token>` Cookie

Claims 结构：
```rust
pub struct Claims {
    pub sub: i32,        // 用户 ID
    pub username: String, // 用户名
    pub role: String,     // 角色
    pub exp: usize,       // 过期时间
    pub iat: usize,       // 签发时间
}
```

注意：本项目没有使用 Actix-web 的中间件机制做全局认证拦截，而是在每个需要认证的 Handler 中手动调用 `require_auth()` / `require_admin()`。这种方式更灵活，可以精确控制每个端点的权限要求。

---

## 4. 数据模型模块

### 4.1 models/user.rs — 用户模型

| 结构体 | 用途 | 关键字段 |
|--------|------|---------|
| `User` | 数据库查询结果映射 | id, username, email, password_hash, role, is_active |
| `NewUser` | 插入新用户 | username, email, password_hash, role(默认"user") |
| `UpdateUser` | 更新用户（AsChangeset） | 所有字段均为 Option，只更新非 None 字段 |
| `UserResponse` | API 响应 DTO | 排除 password_hash，包含 From<User> 转换 |
| `LoginRequest` | 登录请求 | username_or_email, password, remember_me? |
| `RegisterRequest` | 注册请求（带验证） | username(3-50字符), email(格式验证), password(≥6字符) |
| `UpdateProfileRequest` | 更新个人资料 | username?, avatar?, bio? |
| `AdminUpdateUserRequest` | 管理员更新用户 | username?, email?, role?, is_active? |

设计要点：
- `UserResponse` 通过 `From<User>` 自动转换，确保 `password_hash` 永远不会泄露到 API 响应
- `RegisterRequest` 使用 `validator` crate 进行声明式验证
- `UpdateUser` 使用 Diesel 的 `AsChangeset`，`Option::None` 的字段不会被更新

### 4.2 models/post.rs — 文章模型

| 结构体 | 用途 |
|--------|------|
| `Post` | 数据库映射，包含 content(Markdown) 和 html_content(渲染后) |
| `NewPost` | 插入新文章 |
| `UpdatePost` | 部分更新（AsChangeset），支持 `Option<Option<i32>>` 用于清除 category_id |
| `CreatePostRequest` | 创建请求 DTO |
| `UpdatePostRequest` | 更新请求 DTO |
| `PostResponse` | 完整文章响应，包含关联的 author、category、tags |
| `PostListItem` | 列表项（不含 content/html_content，减少传输量） |
| `PostListResponse` | 分页列表响应 { posts, total, page, per_page, total_pages } |
| `PostQuery` | 查询参数（分页、状态筛选、分类/标签/作者筛选、搜索） |

设计要点：
- 文章同时存储 Markdown 原文和渲染后的 HTML，创建/更新时自动渲染
- `slug` 由标题自动生成（通过 `slug::slugify`），用于 SEO 友好的 URL
- `excerpt` 自动从内容生成（最多 200 字符），用于列表展示
- `PostListItem` 不包含完整内容，优化列表查询性能

### 4.3 models/comment.rs — 评论模型

| 结构体 | 用途 |
|--------|------|
| `Comment` | 数据库映射 |
| `NewComment` | 插入新评论 |
| `CreateCommentRequest` | 创建请求 { content, parent_id? } |
| `CommentResponse` | 响应 DTO，包含关联的 user 信息 |

设计要点：
- `parent_id` 支持评论回复（单层嵌套）
- `status` 默认为 "pending"，需管理员审核
- 评论内容通过 `ammonia::clean()` 清理 HTML，防止 XSS

### 4.4 models/category.rs & tag.rs — 分类与标签

分类和标签都使用 `name + slug` 模式，slug 自动生成。

标签与文章通过 `post_tags` 关联表实现多对多关系：
```rust
pub struct PostTag {
    pub post_id: i32,
    pub tag_id: i32,
}
```

### 4.5 models/site_config.rs — 站点配置

Key-Value 存储模式，支持动态配置：
```rust
pub struct SiteConfig {
    pub id: i32,
    pub key: String,    // 配置键（唯一）
    pub value: String,  // 配置值（字符串，可存 JSON）
    pub updated_at: NaiveDateTime,
}
```

批量更新通过 `UpdateSiteConfigRequest { configs: Vec<ConfigItem> }` 实现。

---

## 5. 服务层模块

### 5.1 services/auth_service.rs — 认证服务

| 函数 | 说明 | 关键逻辑 |
|------|------|---------|
| `register()` | 用户注册 | 检查用户名/邮箱唯一性 → bcrypt 哈希密码 → 插入用户 |
| `login()` | 用户登录 | 查询用户 → 检查 is_active → 验证密码 → 生成 JWT |
| `get_current_user()` | 获取当前用户 | 通过 user_id 查询并返回 UserResponse |

登录支持用户名或邮箱登录（`username.eq(input).or(email.eq(input))`）。

### 5.2 services/post_service.rs — 文章服务

| 函数 | 说明 | 关键逻辑 |
|------|------|---------|
| `create_post()` | 创建文章 | Markdown→HTML + 生成摘要 + 生成 slug + 关联标签 |
| `update_post()` | 更新文章 | 部分更新 + 重新渲染内容 + 更新标签关联 |
| `delete_post()` | 删除文章 | 级联删除（依赖数据库外键） |
| `get_post_by_id()` | 按 ID 获取 | 关联查询 author + category + tags |
| `get_post_by_slug()` | 按 slug 获取 | 同上 + 自增浏览量 |
| `list_posts()` | 分页列表 | 支持 status/category/author/tag/search 多维筛选 |

`list_posts()` 使用 Diesel 的 `into_boxed()` 动态构建查询条件，支持灵活的组合筛选。

### 5.3 services/comment_service.rs — 评论服务

| 函数 | 说明 |
|------|------|
| `list_comments_for_post()` | 获取文章评论，支持三种模式：全部/已审核/已审核+自己的待审核 |
| `create_comment()` | 创建评论，自动清理 HTML 内容 |
| `approve_comment()` | 审核通过 |
| `reject_comment()` | 审核拒绝 |
| `delete_comment()` | 删除评论 |
| `list_all_comments()` | 管理员分页查看所有评论 |

评论可见性逻辑：
- 管理员（`include_pending=true`）：看到所有评论
- 已登录用户：看到已审核的 + 自己的待审核评论
- 未登录用户：只看到已审核的评论

### 5.4 services/stats_service.rs — 统计服务

`get_dashboard_stats()` 一次性聚合仪表盘所需的所有统计数据：

```rust
pub struct DashboardStats {
    pub total_users: i64,
    pub total_posts: i64,
    pub total_published_posts: i64,
    pub total_comments: i64,
    pub pending_comments: i64,
    pub total_views: i64,          // SUM(posts.view_count)
    pub recent_posts: Vec<RecentPost>, // 最近 5 篇文章
}
```

---

## 6. 控制器模块

### 6.1 handlers/auth_handler.rs — 认证控制器

除了标准的 register/login/logout/me 端点外，还提供两个被其他 Handler 复用的辅助函数：

| 函数 | 说明 |
|------|------|
| `require_auth(req, config)` | 提取并验证 JWT，返回 Claims 或 401 |
| `require_admin(req, config)` | 在 require_auth 基础上检查 role=="admin"，否则 403 |

这两个函数是整个权限控制体系的核心，被 post_handler、comment_handler、admin_handler 等广泛调用。

### 6.2 handlers/post_handler.rs — 文章控制器

| 端点 | 权限检查 | 特殊逻辑 |
|------|---------|---------|
| `list_posts` | 无 | 公开接口 |
| `get_post` | 无 | 通过 slug 获取，自增浏览量 |
| `create_post` | require_auth | 使用 claims.sub 作为 author_id |
| `update_post` | require_auth + 所有权 | 检查 author_id == claims.sub 或 admin |
| `delete_post` | require_auth + 所有权 | 同上 |
| `search_posts` | 无 | 默认只搜索 published 状态 |
| `admin_list_posts` | require_admin | 包含所有状态的文章 |

### 6.3 handlers/page_handler.rs — SSR 页面控制器

负责博客前台的服务端渲染，使用 Tera 模板引擎：

| 页面 | 路径 | 模板 | 数据 |
|------|------|------|------|
| 首页 | `/` | `blog/index.html` | 文章列表 + 分类 + 标签 |
| 文章详情 | `/post/{slug}` | `blog/post.html` | 文章 + 评论 |
| 搜索 | `/search` | `blog/search.html` | 搜索结果 |
| 登录 | `/login` | `auth/login.html` | 基础上下文 |
| 注册 | `/register` | `auth/register.html` | 基础上下文 |

`get_base_context()` 为所有页面注入公共数据：site_name、site_url、当前用户信息（如已登录）。

---

## 7. 工具模块

### 7.1 utils/markdown.rs — Markdown 处理

两个核心函数：

`markdown_to_html(markdown: &str) → String`
- 使用 pulldown-cmark 解析，启用扩展语法（表格、脚注、删除线、任务列表）
- 通过 ammonia::clean() 清理输出 HTML，防止 XSS

`generate_excerpt(content: &str, max_length: usize) → String`
- 过滤掉 Markdown 标题行（`#`）和代码块标记（`` ``` ``）
- 在单词边界处截断，追加 `...`
- 正确处理 Unicode 字符（使用 `char_indices` 而非字节切片）

---

## 8. 测试模块

```
tests/
├── common/mod.rs            # 测试公共配置（测试数据库连接、Config）
├── auth_tests.rs            # JWT + Markdown + 摘要生成测试 (42 用例)
├── user_service_tests.rs    # 用户模型验证测试 (32 用例)
├── post_tests.rs            # 文章模型与查询测试 (32 用例)
├── comment_tests.rs         # 评论模型与错误处理测试 (31 用例)
├── tag_service_tests.rs     # 标签模型测试 (30 用例)
├── category_service_tests.rs # 分类模型测试 (27 用例)
├── stats_service_tests.rs   # 统计与站点配置测试 (25 用例)
├── api_integration_tests.rs # HTTP API 集成测试 (23 用例)
└── e2e_tests.rs             # 端到端流程测试 (16 用例)
```

测试分三层：
- 单元测试：验证数据模型、序列化/反序列化、验证规则、边界值
- 集成测试：通过 `actix_web::test` 测试单个 API 端点
- 端到端测试：模拟完整用户操作流程（注册→登录→操作→权限验证）
