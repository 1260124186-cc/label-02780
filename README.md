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
| 博客前台 | http://localhost:8082 |
| 管理后台 | http://localhost:8082/admin/ |
| 管理后台登录 | http://localhost:8082/admin/login.html |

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
| 认证 | JWT (jsonwebtoken) |
| 密码加密 | bcrypt |
| Markdown | pulldown-cmark + ammonia |
| 管理后台 | 原生 HTML/JS + Tailwind CSS |
| 反向代理 | Nginx |
| 容器化 | Docker + Docker Compose |
| 数据库 | PostgreSQL 15 |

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
│   │   └── 2024-01-01-000000_create_tables/
│   │       ├── up.sql              # 建表 + 初始数据
│   │       └── down.sql            # 回滚脚本
│   ├── src/
│   │   ├── main.rs                 # 入口：服务启动 & 路由注册
│   │   ├── lib.rs                  # 库入口
│   │   ├── config.rs               # 环境变量配置
│   │   ├── db.rs                   # 数据库连接池
│   │   ├── schema.rs               # Diesel schema
│   │   ├── errors.rs               # 统一错误处理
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
│   │   │   ├── post_service.rs
│   │   │   ├── category_service.rs
│   │   │   ├── tag_service.rs
│   │   │   ├── comment_service.rs
│   │   │   └── stats_service.rs
│   │   ├── middleware/
│   │   │   ├── mod.rs
│   │   │   └── auth.rs             # JWT 认证中间件
│   │   └── utils/
│   │       ├── mod.rs
│   │       └── markdown.rs         # Markdown 渲染
│   ├── templates/                  # Tera 模板（博客前台 SSR）
│   │   ├── base.html               # 基础布局
│   │   ├── blog/
│   │   │   ├── index.html          # 首页（文章列表）
│   │   │   ├── post.html           # 文章详情
│   │   │   └── search.html         # 搜索页
│   │   └── auth/
│   │       ├── login.html          # 登录页
│   │       └── register.html       # 注册页
│   ├── static/                     # 前台静态资源
│   │   ├── css/style.css
│   │   └── js/app.js
│   └── tests/                      # 集成测试
│       ├── common/mod.rs
│       ├── auth_tests.rs
│       ├── post_tests.rs
│       └── comment_tests.rs
└── frontend-admin/                 # 管理后台（SPA）
    ├── Dockerfile                  # Nginx Docker 构建
    ├── nginx.conf                  # Nginx 配置（反向代理 + 静态文件）
    └── public/
        ├── login.html              # 管理后台登录页
        ├── index.html              # 管理后台主页（SPA 入口）
        ├── css/style.css           # 自定义样式（含自定义下拉框）
        └── js/
            ├── api.js              # API 封装 + Toast + 确认弹窗 + 自定义下拉框
            ├── pages.js            # 各页面渲染逻辑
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

## API 接口

### 认证

| 方法 | 路径 | 说明 |
|------|------|------|
| POST | /api/auth/register | 用户注册 |
| POST | /api/auth/login | 用户登录 |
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
| GET | /api/admin/stats | 仪表盘统计数据 |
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
- **评论管理**：评论列表（搜索、状态筛选、分页）、通过/拒绝/删除评论
- **用户管理**：用户列表（搜索、角色筛选、分页）、启用/禁用用户
- **系统设置**：站点名称、描述、关键词、注册开关、评论审核开关

## 架构说明

```
浏览器 → Nginx (8082)
           ├── /admin/*     → 管理后台静态文件 (SPA)
           ├── /api/*       → 反向代理 → Actix-web (8080) → PostgreSQL
           ├── /static/*    → 反向代理 → Actix-web 静态文件
           └── /*           → 反向代理 → Actix-web SSR 页面
```

Nginx 作为统一入口，将管理后台静态文件、API 请求和博客前台 SSR 页面统一代理，对外只暴露 8082 端口。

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
| SITE_URL | 站点 URL | http://localhost:8082 |
