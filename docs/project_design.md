# RustBlog - 全功能博客系统设计文档

## 1. 项目概述

RustBlog 是一个基于 Rust 语言开发的全功能博客系统，采用 Actix-web 框架构建后端 RESTful API，使用 Diesel ORM 操作 PostgreSQL 数据库，前端采用 Tera 模板引擎渲染服务端页面，配合 Tailwind CSS 实现现代化 UI。

## 2. 技术栈

| 层级 | 技术选型 | 版本 |
|------|---------|------|
| 语言 | Rust | 2021 Edition |
| Web 框架 | Actix-web | 4.x |
| ORM | Diesel | 2.x |
| 数据库 | PostgreSQL | 15+ |
| 模板引擎 | Tera | 1.x |
| 认证 | JWT (jsonwebtoken) | 9.x |
| 密码加密 | bcrypt | 0.15 |
| 日志 | tracing + tracing-subscriber | 0.1 |
| 序列化 | serde + serde_json | 1.x |
| 配置管理 | dotenv + config | - |
| CSS 框架 | Tailwind CSS (CDN) | 3.x |
| Markdown | pulldown-cmark | 0.10 |

## 3. 系统架构

```
┌─────────────────────────────────────────────────┐
│                   客户端 (Browser)                │
└──────────────────────┬──────────────────────────┘
                       │ HTTP
┌──────────────────────▼──────────────────────────┐
│              Actix-web Server                     │
│  ┌─────────────────────────────────────────────┐ │
│  │           中间件层 (Middleware)               │ │
│  │  - JWT 认证中间件                            │ │
│  │  - 请求日志中间件                            │ │
│  │  - CORS 中间件                               │ │
│  │  - 错误处理中间件                            │ │
│  └─────────────────────┬───────────────────────┘ │
│  ┌─────────────────────▼───────────────────────┐ │
│  │           控制器层 (Controllers/Handlers)     │ │
│  │  - auth_controller    (认证相关)             │ │
│  │  - user_controller    (用户管理)             │ │
│  │  - post_controller    (文章管理)             │ │
│  │  - comment_controller (评论管理)             │ │
│  │  - admin_controller   (管理后台)             │ │
│  │  - page_controller    (前台页面)             │ │
│  └─────────────────────┬───────────────────────┘ │
│  ┌─────────────────────▼───────────────────────┐ │
│  │           服务层 (Services)                   │ │
│  │  - auth_service       (认证逻辑)             │ │
│  │  - user_service       (用户业务)             │ │
│  │  - post_service       (文章业务)             │ │
│  │  - comment_service    (评论业务)             │ │
│  │  - category_service   (分类业务)             │ │
│  │  - tag_service        (标签业务)             │ │
│  │  - stats_service      (统计分析)             │ │
│  └─────────────────────┬───────────────────────┘ │
│  ┌─────────────────────▼───────────────────────┐ │
│  │           数据访问层 (Repository/Models)      │ │
│  │  - Diesel Schema                             │ │
│  │  - Data Models                               │ │
│  │  - Query Builders                            │ │
│  └─────────────────────┬───────────────────────┘ │
└──────────────────────────────────────────────────┘
                       │
┌──────────────────────▼──────────────────────────┐
│              PostgreSQL Database                  │
└─────────────────────────────────────────────────┘
```

## 4. 数据库设计

### 4.1 ER 关系图

```
users (1) ──── (N) posts
users (1) ──── (N) comments
posts (1) ──── (N) comments
posts (N) ──── (N) tags       (通过 post_tags 关联表)
posts (N) ──── (1) categories
```

### 4.2 表结构

#### users 表
| 字段 | 类型 | 约束 | 说明 |
|------|------|------|------|
| id | SERIAL | PK | 主键 |
| username | VARCHAR(50) | UNIQUE, NOT NULL | 用户名 |
| email | VARCHAR(100) | UNIQUE, NOT NULL | 邮箱 |
| password_hash | VARCHAR(255) | NOT NULL | 加密密码 |
| role | VARCHAR(20) | NOT NULL, DEFAULT 'user' | 角色 (user/admin) |
| avatar | VARCHAR(255) | NULLABLE | 头像URL |
| bio | TEXT | NULLABLE | 个人简介 |
| is_active | BOOLEAN | DEFAULT true | 是否启用 |
| created_at | TIMESTAMP | NOT NULL | 创建时间 |
| updated_at | TIMESTAMP | NOT NULL | 更新时间 |

#### posts 表
| 字段 | 类型 | 约束 | 说明 |
|------|------|------|------|
| id | SERIAL | PK | 主键 |
| title | VARCHAR(200) | NOT NULL | 标题 |
| slug | VARCHAR(200) | UNIQUE, NOT NULL | URL 别名 |
| content | TEXT | NOT NULL | Markdown 内容 |
| html_content | TEXT | NOT NULL | 渲染后 HTML |
| excerpt | VARCHAR(500) | NULLABLE | 摘要 |
| cover_image | VARCHAR(255) | NULLABLE | 封面图 |
| author_id | INTEGER | FK -> users.id | 作者 |
| category_id | INTEGER | FK -> categories.id | 分类 |
| status | VARCHAR(20) | DEFAULT 'draft' | 状态 (draft/published) |
| view_count | INTEGER | DEFAULT 0 | 浏览量 |
| created_at | TIMESTAMP | NOT NULL | 创建时间 |
| updated_at | TIMESTAMP | NOT NULL | 更新时间 |
| published_at | TIMESTAMP | NULLABLE | 发布时间 |

#### categories 表
| 字段 | 类型 | 约束 | 说明 |
|------|------|------|------|
| id | SERIAL | PK | 主键 |
| name | VARCHAR(50) | UNIQUE, NOT NULL | 分类名 |
| slug | VARCHAR(50) | UNIQUE, NOT NULL | URL 别名 |
| description | TEXT | NULLABLE | 描述 |
| created_at | TIMESTAMP | NOT NULL | 创建时间 |

#### tags 表
| 字段 | 类型 | 约束 | 说明 |
|------|------|------|------|
| id | SERIAL | PK | 主键 |
| name | VARCHAR(50) | UNIQUE, NOT NULL | 标签名 |
| slug | VARCHAR(50) | UNIQUE, NOT NULL | URL 别名 |
| created_at | TIMESTAMP | NOT NULL | 创建时间 |

#### post_tags 关联表
| 字段 | 类型 | 约束 | 说明 |
|------|------|------|------|
| post_id | INTEGER | FK -> posts.id | 文章ID |
| tag_id | INTEGER | FK -> tags.id | 标签ID |
| PK | (post_id, tag_id) | | 联合主键 |

#### comments 表
| 字段 | 类型 | 约束 | 说明 |
|------|------|------|------|
| id | SERIAL | PK | 主键 |
| content | TEXT | NOT NULL | 评论内容 |
| post_id | INTEGER | FK -> posts.id | 文章ID |
| user_id | INTEGER | FK -> users.id | 用户ID |
| parent_id | INTEGER | FK -> comments.id, NULLABLE | 父评论ID |
| status | VARCHAR(20) | DEFAULT 'pending' | 状态 (pending/approved/rejected) |
| created_at | TIMESTAMP | NOT NULL | 创建时间 |
| updated_at | TIMESTAMP | NOT NULL | 更新时间 |

#### site_configs 表
| 字段 | 类型 | 约束 | 说明 |
|------|------|------|------|
| id | SERIAL | PK | 主键 |
| key | VARCHAR(100) | UNIQUE, NOT NULL | 配置键 |
| value | TEXT | NOT NULL | 配置值 |
| updated_at | TIMESTAMP | NOT NULL | 更新时间 |

## 5. API 设计

### 5.1 认证接口
| 方法 | 路径 | 说明 | 权限 |
|------|------|------|------|
| POST | /api/auth/register | 用户注册 | 公开 |
| POST | /api/auth/login | 用户登录 | 公开 |
| POST | /api/auth/logout | 退出登录 | 已登录 |
| GET | /api/auth/me | 获取当前用户 | 已登录 |

### 5.2 用户管理接口
| 方法 | 路径 | 说明 | 权限 |
|------|------|------|------|
| GET | /api/users | 用户列表 | 管理员 |
| GET | /api/users/{id} | 用户详情 | 管理员 |
| PUT | /api/users/{id} | 更新用户 | 管理员 |
| PUT | /api/users/{id}/toggle | 启用/禁用用户 | 管理员 |
| PUT | /api/users/profile | 更新个人资料 | 已登录 |

### 5.3 文章接口
| 方法 | 路径 | 说明 | 权限 |
|------|------|------|------|
| GET | /api/posts | 文章列表 | 公开 |
| GET | /api/posts/{slug} | 文章详情 | 公开 |
| POST | /api/posts | 创建文章 | 已登录 |
| PUT | /api/posts/{id} | 更新文章 | 作者/管理员 |
| DELETE | /api/posts/{id} | 删除文章 | 作者/管理员 |
| GET | /api/posts/search | 搜索文章 | 公开 |

### 5.4 分类与标签接口
| 方法 | 路径 | 说明 | 权限 |
|------|------|------|------|
| GET | /api/categories | 分类列表 | 公开 |
| POST | /api/categories | 创建分类 | 管理员 |
| PUT | /api/categories/{id} | 更新分类 | 管理员 |
| DELETE | /api/categories/{id} | 删除分类 | 管理员 |
| GET | /api/tags | 标签列表 | 公开 |
| POST | /api/tags | 创建标签 | 管理员 |
| DELETE | /api/tags/{id} | 删除标签 | 管理员 |

### 5.5 评论接口
| 方法 | 路径 | 说明 | 权限 |
|------|------|------|------|
| GET | /api/posts/{id}/comments | 文章评论列表 | 公开 |
| POST | /api/posts/{id}/comments | 发表评论 | 已登录 |
| PUT | /api/comments/{id}/approve | 审核评论 | 管理员 |
| DELETE | /api/comments/{id} | 删除评论 | 管理员 |

### 5.6 管理后台接口
| 方法 | 路径 | 说明 | 权限 |
|------|------|------|------|
| GET | /api/admin/stats | 统计数据 | 管理员 |
| GET | /api/admin/configs | 获取配置 | 管理员 |
| PUT | /api/admin/configs | 更新配置 | 管理员 |

## 6. 目录结构

```
rust-blog/
├── Cargo.toml
├── .env
├── .env.example
├── diesel.toml
├── migrations/
│   └── 2024-01-01-000000_create_tables/
│       ├── up.sql
│       └── down.sql
├── src/
│   ├── main.rs                 # 入口
│   ├── config.rs               # 配置管理
│   ├── db.rs                   # 数据库连接池
│   ├── schema.rs               # Diesel schema
│   ├── errors.rs               # 统一错误处理
│   ├── models/                 # 数据模型
│   │   ├── mod.rs
│   │   ├── user.rs
│   │   ├── post.rs
│   │   ├── category.rs
│   │   ├── tag.rs
│   │   ├── comment.rs
│   │   └── site_config.rs
│   ├── services/               # 业务逻辑层
│   │   ├── mod.rs
│   │   ├── auth_service.rs
│   │   ├── user_service.rs
│   │   ├── post_service.rs
│   │   ├── category_service.rs
│   │   ├── tag_service.rs
│   │   ├── comment_service.rs
│   │   └── stats_service.rs
│   ├── handlers/               # 控制器层
│   │   ├── mod.rs
│   │   ├── auth_handler.rs
│   │   ├── user_handler.rs
│   │   ├── post_handler.rs
│   │   ├── category_handler.rs
│   │   ├── tag_handler.rs
│   │   ├── comment_handler.rs
│   │   ├── admin_handler.rs
│   │   └── page_handler.rs
│   ├── middleware/              # 中间件
│   │   ├── mod.rs
│   │   └── auth.rs
│   └── utils/                  # 工具函数
│       ├── mod.rs
│       └── markdown.rs
├── templates/                  # Tera 模板
│   ├── base.html
│   ├── blog/
│   │   ├── index.html
│   │   ├── post.html
│   │   └── search.html
│   ├── auth/
│   │   ├── login.html
│   │   └── register.html
│   └── admin/
│       ├── base.html
│       ├── dashboard.html
│       ├── posts.html
│       ├── post_edit.html
│       ├── users.html
│       ├── categories.html
│       ├── comments.html
│       └── settings.html
├── static/
│   ├── css/
│   │   └── style.css
│   └── js/
│       └── app.js
└── tests/
    ├── common/
    │   └── mod.rs
    ├── auth_tests.rs
    ├── post_tests.rs
    └── comment_tests.rs
```

## 7. 安全设计

- 密码使用 bcrypt 加密存储 (cost factor = 12)
- JWT Token 有效期 24h，支持 remember_me 延长至 7 天
- 所有用户输入经过验证和过滤
- SQL 注入防护：Diesel ORM 参数化查询
- XSS 防护：Tera 模板自动转义 + 输入过滤
- CSRF 防护：API 使用 JWT Bearer Token
- 敏感接口限流保护

## 8. 部署方案

- Docker + docker-compose 一键部署
- 支持环境变量配置
- PostgreSQL 数据持久化
- 生产环境使用 release 编译优化
