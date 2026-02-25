# RustBlog 架构设计文档

## 1. 系统总览

RustBlog 采用经典的三层架构（Controller → Service → Repository），通过 Nginx 反向代理统一对外暴露 8081 端口，内部将请求分发到管理后台 SPA 静态文件和 Actix-web 后端服务。

### 1.1 请求流转全景

```
                          ┌─────────────────────────────┐
                          │        浏览器 (Browser)       │
                          └──────────────┬──────────────┘
                                         │ HTTP :8081
                          ┌──────────────▼──────────────┐
                          │     Nginx (frontend-admin)    │
                          │         统一入口网关           │
                          └──┬──────────┬──────────┬────┘
                             │          │          │
                    /admin/* │   /api/* │   /* SSR │  /static/*
                             │          │          │
                    ┌────────▼──┐  ┌────▼────┐  ┌─▼──────────┐
                    │ SPA 静态   │  │ Actix   │  │ Actix SSR  │
                    │ HTML/JS/  │  │ REST    │  │ Tera 模板   │
                    │ CSS 文件   │  │ API     │  │ 渲染页面    │
                    └───────────┘  └────┬────┘  └─────┬──────┘
                                        │             │
                                   ┌────▼─────────────▼────┐
                                   │    PostgreSQL 15       │
                                   │    数据持久化层         │
                                   └───────────────────────┘
```

### 1.2 双前端架构

本项目采用"双前端"设计：

| 前端 | 技术方案 | 路径 | 渲染方式 | 用途 |
|------|---------|------|---------|------|
| 博客前台 | Tera 模板 + Tailwind CSS | `/*` | SSR（服务端渲染） | 面向读者的博客浏览 |
| 管理后台 | 原生 HTML/JS + Tailwind CSS | `/admin/*` | SPA（单页应用） | 面向管理员的后台管理 |

设计思路：
- 博客前台使用 SSR 有利于 SEO 和首屏加载速度
- 管理后台使用 SPA 提供更流畅的交互体验，无需 SEO
- 两者共享同一套 REST API，降低后端复杂度

## 2. 后端分层架构

```
┌─────────────────────────────────────────────────────────────┐
│                     Actix-web Server                         │
│                                                              │
│  ┌────────────────────────────────────────────────────────┐  │
│  │  中间件层 (Middleware)                                   │  │
│  │  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌───────────┐ │  │
│  │  │  CORS    │→│  Logger  │→│ Tracing  │→│ JWT Auth  │ │  │
│  │  └──────────┘ └──────────┘ └──────────┘ └───────────┘ │  │
│  └────────────────────────┬───────────────────────────────┘  │
│                           ▼                                   │
│  ┌────────────────────────────────────────────────────────┐  │
│  │  控制器层 (Handlers)                                     │  │
│  │  职责：请求解析、参数验证、权限检查、响应构建              │  │
│  │                                                          │  │
│  │  auth_handler ─── user_handler ─── post_handler          │  │
│  │  category_handler ─ tag_handler ─ comment_handler        │  │
│  │  admin_handler ─── page_handler                          │  │
│  └────────────────────────┬───────────────────────────────┘  │
│                           ▼                                   │
│  ┌────────────────────────────────────────────────────────┐  │
│  │  服务层 (Services)                                       │  │
│  │  职责：核心业务逻辑、数据组装、事务协调                    │  │
│  │                                                          │  │
│  │  auth_service ─── user_service ─── post_service          │  │
│  │  category_service ─ tag_service ─ comment_service        │  │
│  │  stats_service                                           │  │
│  └────────────────────────┬───────────────────────────────┘  │
│                           ▼                                   │
│  ┌────────────────────────────────────────────────────────┐  │
│  │  数据访问层 (Models + Schema)                            │  │
│  │  职责：ORM 映射、数据结构定义、查询构建                    │  │
│  │                                                          │  │
│  │  Diesel Schema ─── Data Models ─── Request/Response DTO  │  │
│  └────────────────────────┬───────────────────────────────┘  │
│                           ▼                                   │
│  ┌────────────────────────────────────────────────────────┐  │
│  │  基础设施层                                               │  │
│  │  config.rs (配置) ─ db.rs (连接池) ─ errors.rs (错误)    │  │
│  │  utils/markdown.rs (Markdown 渲染)                       │  │
│  └────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
```

### 2.1 各层职责边界

| 层级 | 文件位置 | 职责 | 不应做的事 |
|------|---------|------|-----------|
| Handler | `src/handlers/` | 解析 HTTP 请求、调用 Service、构建 HTTP 响应 | 不应包含业务逻辑或直接操作数据库 |
| Service | `src/services/` | 实现业务逻辑、协调多个数据操作、数据转换 | 不应感知 HTTP 协议细节 |
| Model | `src/models/` | 定义数据结构、ORM 映射、请求/响应 DTO | 不应包含业务逻辑 |
| Middleware | `src/middleware/` | 横切关注点：认证、日志、CORS | 不应包含具体业务逻辑 |

### 2.2 数据流示例：用户登录

```
浏览器 POST /api/auth/login
  │
  ▼
Nginx 反向代理 → Actix-web
  │
  ▼
CORS 中间件 → Logger 中间件 → Tracing 中间件
  │
  ▼
auth_handler::login()
  ├── 1. 解析 JSON Body → LoginRequest
  ├── 2. 调用 auth_service::login()
  │     ├── 2a. 通过 username/email 查询 users 表
  │     ├── 2b. 检查用户是否被禁用 (is_active)
  │     ├── 2c. bcrypt::verify() 验证密码
  │     ├── 2d. 根据 remember_me 计算 Token 过期时间
  │     └── 2e. create_token() 生成 JWT
  ├── 3. 设置 Cookie (httpOnly)
  └── 4. 返回 JSON { token, user }
```

### 2.3 数据流示例：创建文章

```
浏览器 POST /api/posts (Authorization: Bearer <token>)
  │
  ▼
post_handler::create_post()
  ├── 1. require_auth() → 从 Header/Cookie 提取并验证 JWT
  ├── 2. 解析 JSON Body → CreatePostRequest
  ├── 3. 调用 post_service::create_post()
  │     ├── 3a. markdown_to_html() 渲染 Markdown → HTML
  │     ├── 3b. generate_excerpt() 生成摘要
  │     ├── 3c. slugify() 生成 URL 别名
  │     ├── 3d. INSERT INTO posts
  │     ├── 3e. INSERT INTO post_tags (关联标签)
  │     └── 3f. 若 status=published，设置 published_at
  └── 4. 返回 201 Created + PostResponse
```

## 3. 认证与授权设计

### 3.1 JWT 认证机制

```
┌──────────┐     POST /api/auth/login      ┌──────────┐
│  浏览器   │ ──────────────────────────────→ │  服务端   │
│          │                                │          │
│          │ ←── 200 { token, user } ────── │ 验证密码  │
│          │     Set-Cookie: token=xxx      │ 生成 JWT │
│          │                                │          │
│  存储     │     GET /api/posts            │          │
│  Token   │ ──────────────────────────────→ │ 验证 JWT │
│          │     Authorization: Bearer xxx  │          │
│          │     或 Cookie: token=xxx       │          │
└──────────┘                                └──────────┘
```

Token 载荷 (Claims)：
```json
{
  "sub": 1,              // 用户 ID
  "username": "admin",   // 用户名
  "role": "admin",       // 角色 (user/admin)
  "exp": 1700000000,     // 过期时间戳
  "iat": 1699900000      // 签发时间戳
}
```

Token 获取优先级：`Authorization: Bearer <token>` → `Cookie: token`

### 3.2 权限模型

```
                    ┌─────────────┐
                    │   公开接口    │  无需认证
                    │ GET /api/posts │
                    │ GET /api/tags  │
                    └──────┬──────┘
                           │
                    ┌──────▼──────┐
                    │  已认证用户   │  require_auth()
                    │ POST /api/posts │
                    │ POST /api/comments │
                    └──────┬──────┘
                           │
                    ┌──────▼──────┐
                    │   管理员     │  require_admin()
                    │ GET /api/admin/* │
                    │ PUT /api/users/* │
                    └─────────────┘
```

三级权限控制：

| 级别 | 函数 | 说明 |
|------|------|------|
| 公开 | 无 | 任何人可访问（文章列表、分类、标签、搜索） |
| 已认证 | `require_auth()` | 需要有效 JWT（创建文章、发表评论、更新个人资料） |
| 管理员 | `require_admin()` | 需要 JWT 且 role="admin"（用户管理、站点配置、评论审核） |

额外的所有权检查：编辑/删除文章时，检查 `author_id == claims.sub || role == "admin"`。

## 4. 错误处理设计

### 4.1 统一错误类型

所有业务错误通过 `AppError` 枚举统一处理，实现了 Actix-web 的 `ResponseError` trait，自动转换为对应的 HTTP 状态码：

| AppError 变体 | HTTP 状态码 | 使用场景 |
|---------------|------------|---------|
| `BadRequest` | 400 | 请求参数格式错误 |
| `Unauthorized` | 401 | 未提供 Token 或 Token 无效 |
| `Forbidden` | 403 | 权限不足（非管理员访问管理接口） |
| `NotFound` | 404 | 资源不存在 |
| `Conflict` | 409 | 数据冲突（用户名/邮箱重复） |
| `ValidationError` | 422 | 业务验证失败（字段长度、格式） |
| `InternalError` | 500 | 服务器内部错误 |

### 4.2 错误转换链

```
diesel::result::Error ──→ AppError::NotFound / Conflict / InternalError
r2d2::Error ────────────→ AppError::InternalError("数据库连接错误")
bcrypt::BcryptError ────→ AppError::InternalError("密码加密错误")
jsonwebtoken::Error ────→ AppError::Unauthorized("令牌无效")
```

统一响应格式：
```json
{
  "code": 404,
  "message": "资源未找到"
}
```

## 5. 数据库设计

### 5.1 ER 关系图

```
┌──────────┐     1:N     ┌──────────┐     N:1     ┌────────────┐
│  users   │────────────→│  posts   │←────────────│ categories │
│          │             │          │             │            │
│ id (PK)  │             │ id (PK)  │             │ id (PK)    │
│ username │             │ title    │             │ name       │
│ email    │             │ slug     │             │ slug       │
│ password │             │ content  │             │ description│
│ role     │             │ author_id│             └────────────┘
│ is_active│             │ category │
└────┬─────┘             │ status   │
     │                   └────┬─────┘
     │                        │
     │  1:N    ┌──────────┐   │ N:N    ┌────────────┐
     └───────→│ comments │   ├───────→│ post_tags  │
              │          │   │        │ (关联表)    │
              │ id (PK)  │   │        │ post_id    │
              │ content  │   │        │ tag_id     │
              │ post_id  │   │        └─────┬──────┘
              │ user_id  │   │              │
              │ parent_id│   │        ┌─────▼──────┐
              │ status   │   │        │   tags     │
              └──────────┘   │        │ id (PK)   │
                             │        │ name      │
                             │        │ slug      │
┌──────────────┐             │        └───────────┘
│ site_configs │             │
│ id (PK)      │             │
│ key (UNIQUE) │             │
│ value        │             │
└──────────────┘
```

### 5.2 关键设计决策

| 决策 | 方案 | 理由 |
|------|------|------|
| 文章内容存储 | 同时存 Markdown 原文 + 渲染后 HTML | 编辑时用原文，展示时直接用 HTML，避免每次渲染 |
| 文章 URL | 使用 slug 而非 ID | SEO 友好，URL 可读性好 |
| 评论审核 | 默认 pending 状态 | 防止垃圾评论，管理员审核后才显示 |
| 评论嵌套 | parent_id 自引用 | 支持回复功能，单层嵌套 |
| 站点配置 | key-value 表 | 灵活扩展，无需修改表结构 |
| 软删除 | 用户使用 is_active 标记 | 保留数据完整性，支持恢复 |

## 6. 安全设计

### 6.1 安全防护矩阵

| 威胁 | 防护措施 | 实现位置 |
|------|---------|---------|
| SQL 注入 | Diesel ORM 参数化查询 | 所有数据库操作 |
| XSS 攻击 | ammonia 清理 HTML + Tera 自动转义 | `markdown_to_html()` + 模板层 |
| 密码泄露 | bcrypt 哈希存储 (cost=12) | `auth_service::register()` |
| Token 伪造 | HMAC-SHA256 签名验证 | `middleware/auth.rs` |
| CSRF 攻击 | JWT Bearer Token + httpOnly Cookie | `auth_handler::login()` |
| 评论注入 | ammonia::clean() 清理用户输入 | `comment_service::create_comment()` |
| 越权操作 | 三级权限检查 + 所有权验证 | Handler 层 |

### 6.2 Markdown 渲染安全流程

```
用户输入 Markdown
  │
  ▼
pulldown-cmark 解析 (启用 Tables/Footnotes/Strikethrough/Tasklists)
  │
  ▼
生成原始 HTML
  │
  ▼
ammonia::clean() 清理危险标签
  ├── 移除 <script> 标签
  ├── 移除 onerror/onclick 等事件属性
  ├── 移除 javascript: 协议链接
  └── 保留安全标签 (<p>, <strong>, <a href>, <img src> 等)
  │
  ▼
安全的 HTML 输出
```

## 7. 容器化部署架构

```
docker-compose.yml
  │
  ├── db (postgres:15-alpine)
  │   ├── 端口: 5435:5432 (仅开发调试)
  │   ├── 数据卷: pgdata
  │   ├── 初始化: up.sql → docker-entrypoint-initdb.d
  │   └── 健康检查: pg_isready
  │
  ├── backend (Rust Actix-web)
  │   ├── 内部端口: 8080
  │   ├── 依赖: db (健康检查通过后启动)
  │   └── 环境变量: DATABASE_URL, JWT_SECRET, ...
  │
  └── frontend-admin (Nginx)
      ├── 端口: 8081:80 (对外唯一入口)
      ├── 依赖: backend
      └── 反向代理规则:
          ├── /admin/*  → 本地静态文件
          ├── /api/*    → backend:8080
          ├── /static/* → backend:8080 (7天缓存)
          └── /*        → backend:8080 (SSR)
```

### 7.1 Nginx 路由策略

| 路径模式 | 目标 | 缓存策略 | 说明 |
|---------|------|---------|------|
| `/admin/*` | 本地 SPA 文件 | Nginx 默认 | 管理后台单页应用 |
| `/api/*` | `backend:8080` | 无缓存 | REST API 接口 |
| `/static/*` | `backend:8080` | 7天 + immutable | 前台静态资源 |
| `/*` | `backend:8080` | 无缓存 | 博客前台 SSR 页面 |

Nginx 同时启用 Gzip 压缩（text/plain, text/css, application/json, application/javascript, text/xml），最小压缩阈值 256 字节。
