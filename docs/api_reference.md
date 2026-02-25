# RustBlog API 参考文档

## 概述

- 基础路径：`/api`
- 内容类型：`application/json`
- 认证方式：`Authorization: Bearer <token>` 或 `Cookie: token=<token>`

## 通用响应格式

成功响应：直接返回数据 JSON。

错误响应：
```json
{
  "code": 404,
  "message": "资源未找到"
}
```

| HTTP 状态码 | 含义 |
|------------|------|
| 200 | 成功 |
| 201 | 创建成功 |
| 400 | 请求参数错误 / JSON 格式错误 |
| 401 | 未认证或 Token 无效 |
| 403 | 权限不足 |
| 404 | 资源不存在 |
| 409 | 数据冲突（重复） |
| 422 | 验证错误 |
| 500 | 服务器内部错误 |

---

## 1. 认证接口

### POST /api/auth/register

注册新用户。

权限：公开

请求体：
```json
{
  "username": "newuser",       // 必填，3-50 字符
  "email": "user@example.com", // 必填，有效邮箱格式
  "password": "password123"    // 必填，≥6 字符
}
```

成功响应 `201 Created`：
```json
{
  "message": "注册成功",
  "user": {
    "id": 1,
    "username": "newuser",
    "email": "user@example.com",
    "role": "user",
    "avatar": null,
    "bio": null,
    "is_active": true,
    "created_at": "2024-01-01T00:00:00"
  }
}
```

错误响应：
- `409 Conflict` — 用户名或邮箱已存在
- `422 Unprocessable Entity` — 验证失败（用户名太短、邮箱格式错误、密码太短）

---

### POST /api/auth/login

用户登录，返回 JWT Token。

权限：公开

请求体：
```json
{
  "username_or_email": "newuser",  // 必填，用户名或邮箱
  "password": "password123",       // 必填
  "remember_me": false             // 可选，默认 false
}
```

成功响应 `200 OK`：
```json
{
  "message": "登录成功",
  "token": "eyJhbGciOiJIUzI1NiJ9...",
  "user": {
    "id": 1,
    "username": "newuser",
    "email": "user@example.com",
    "role": "user",
    "avatar": null,
    "bio": null,
    "is_active": true,
    "created_at": "2024-01-01T00:00:00"
  }
}
```

同时设置 `Set-Cookie: token=<jwt>; Path=/; HttpOnly`。

Token 有效期：
- `remember_me=false`：24 小时（由 `JWT_EXPIRATION_HOURS` 配置）
- `remember_me=true`：7 天（由 `JWT_REMEMBER_ME_DAYS` 配置）

错误响应：
- `401 Unauthorized` — 用户名/密码错误 或 用户不存在
- `403 Forbidden` — 账号已被禁用

---

### POST /api/auth/logout

退出登录，清除 Cookie。

权限：公开

成功响应 `200 OK`：
```json
{
  "message": "退出成功"
}
```

同时设置 `Set-Cookie: token=; Path=/; HttpOnly; Max-Age=0`。

---

### GET /api/auth/me

获取当前登录用户信息。

权限：已认证

请求头：`Authorization: Bearer <token>`

成功响应 `200 OK`：
```json
{
  "id": 1,
  "username": "newuser",
  "email": "user@example.com",
  "role": "user",
  "avatar": null,
  "bio": null,
  "is_active": true,
  "created_at": "2024-01-01T00:00:00"
}
```

---

## 2. 用户管理接口

### GET /api/users

获取用户列表（分页）。

权限：管理员

查询参数：
| 参数 | 类型 | 默认值 | 说明 |
|------|------|--------|------|
| `page` | i64 | 1 | 页码 |
| `per_page` | i64 | 20 | 每页数量 |

成功响应 `200 OK`：
```json
{
  "users": [
    {
      "id": 1,
      "username": "admin",
      "email": "admin@example.com",
      "role": "admin",
      "avatar": null,
      "bio": null,
      "is_active": true,
      "created_at": "2024-01-01T00:00:00"
    }
  ],
  "total": 10,
  "page": 1,
  "per_page": 20
}
```

---

### GET /api/users/{id}

获取指定用户详情。

权限：管理员

成功响应 `200 OK`：返回 UserResponse 对象。

---

### PUT /api/users/{id}

管理员更新用户信息。

权限：管理员

请求体（所有字段可选）：
```json
{
  "username": "new_name",
  "email": "new@email.com",
  "role": "admin",
  "is_active": false
}
```

成功响应 `200 OK`：返回更新后的 UserResponse。

---

### PUT /api/users/{id}/toggle

切换用户启用/禁用状态。

权限：管理员

成功响应 `200 OK`：返回更新后的 UserResponse（is_active 取反）。

---

### PUT /api/users/profile

更新当前用户个人资料。

权限：已认证

请求体（所有字段可选）：
```json
{
  "username": "new_name",
  "avatar": "https://example.com/avatar.png",
  "bio": "Hello, I am a developer"
}
```

成功响应 `200 OK`：返回更新后的 UserResponse。

---

## 3. 文章接口

### GET /api/posts

获取文章列表（分页，支持多维筛选）。

权限：公开

查询参数：
| 参数 | 类型 | 默认值 | 说明 |
|------|------|--------|------|
| `page` | i64 | 1 | 页码 |
| `per_page` | i64 | 10 | 每页数量 |
| `status` | String | 无 | 筛选状态：`published` / `draft` |
| `category_id` | i32 | 无 | 按分类筛选 |
| `tag_id` | i32 | 无 | 按标签筛选 |
| `author_id` | i32 | 无 | 按作者筛选 |
| `search` | String | 无 | 搜索标题和内容（模糊匹配） |

成功响应 `200 OK`：
```json
{
  "posts": [
    {
      "id": 1,
      "title": "Hello Rust",
      "slug": "hello-rust",
      "excerpt": "This is a post about Rust...",
      "cover_image": null,
      "author": { "id": 1, "username": "admin", ... },
      "category": { "id": 1, "name": "Technology", "slug": "technology", ... },
      "tags": [
        { "id": 1, "name": "Rust", "slug": "rust", ... }
      ],
      "status": "published",
      "view_count": 42,
      "created_at": "2024-01-01T00:00:00",
      "published_at": "2024-01-01T12:00:00"
    }
  ],
  "total": 50,
  "page": 1,
  "per_page": 10,
  "total_pages": 5
}
```

注意：列表项不包含 `content` 和 `html_content`，减少传输量。

---

### GET /api/posts/{slug}

通过 slug 获取文章详情，同时自增浏览量。

权限：公开

成功响应 `200 OK`：
```json
{
  "id": 1,
  "title": "Hello Rust",
  "slug": "hello-rust",
  "content": "# Hello\n\nThis is **Markdown** content.",
  "html_content": "<h1>Hello</h1>\n<p>This is <strong>Markdown</strong> content.</p>",
  "excerpt": "This is Markdown content.",
  "cover_image": null,
  "author": { ... },
  "category": { ... },
  "tags": [ ... ],
  "status": "published",
  "view_count": 43,
  "created_at": "2024-01-01T00:00:00",
  "updated_at": "2024-01-02T00:00:00",
  "published_at": "2024-01-01T12:00:00"
}
```

---

### POST /api/posts

创建新文章。

权限：已认证

请求体：
```json
{
  "title": "My New Post",           // 必填
  "content": "# Hello\n\nContent",  // 必填，Markdown 格式
  "category_id": 1,                 // 可选
  "tag_ids": [1, 2, 3],             // 可选
  "status": "draft",                // 可选，默认 "draft"
  "cover_image": "https://..."      // 可选
}
```

自动处理：
- `slug` 由 title 自动生成
- `html_content` 由 content 自动渲染
- `excerpt` 由 content 自动生成（最多 200 字符）
- 若 `status="published"`，自动设置 `published_at`

成功响应 `201 Created`：返回完整的 PostResponse。

---

### PUT /api/posts/{id}

更新文章（部分更新）。

权限：已认证 + 文章作者或管理员

请求体（所有字段可选）：
```json
{
  "title": "Updated Title",
  "content": "Updated content",
  "category_id": 2,
  "tag_ids": [1, 3],
  "status": "published",
  "cover_image": null
}
```

更新逻辑：
- 更新 title 时自动重新生成 slug
- 更新 content 时自动重新渲染 html_content 和 excerpt
- 更新 status 为 "published" 且之前未发布时，设置 published_at
- 更新 tag_ids 时，先删除旧关联再插入新关联

成功响应 `200 OK`：返回更新后的 PostResponse。

---

### DELETE /api/posts/{id}

删除文章。

权限：已认证 + 文章作者或管理员

成功响应 `200 OK`：
```json
{
  "message": "文章已删除"
}
```

---

### GET /api/posts/search

搜索文章（仅搜索已发布文章）。

权限：公开

查询参数：与 `GET /api/posts` 相同，但 `status` 默认为 `published`。

---

### GET /api/admin/posts

管理员获取所有文章（包含草稿）。

权限：管理员

查询参数：与 `GET /api/posts` 相同。

---

### GET /api/admin/posts/{id}

管理员通过 ID 获取文章详情。

权限：管理员

---

## 4. 分类接口

### GET /api/categories

获取所有分类（按名称排序）。

权限：公开

成功响应 `200 OK`：
```json
[
  {
    "id": 1,
    "name": "Technology",
    "slug": "technology",
    "description": "Tech articles",
    "created_at": "2024-01-01T00:00:00"
  }
]
```

---

### POST /api/categories

创建分类。

权限：管理员

请求体：
```json
{
  "name": "Technology",
  "slug": "technology",
  "description": "Tech articles"  // 可选
}
```

成功响应 `201 Created`：返回 Category 对象。

---

### PUT /api/categories/{id}

更新分类（部分更新）。

权限：管理员

请求体（所有字段可选）：
```json
{
  "name": "New Name",
  "slug": "new-slug",
  "description": "Updated description"
}
```

---

### DELETE /api/categories/{id}

删除分类。

权限：管理员

成功响应 `200 OK`：
```json
{
  "message": "分类已删除"
}
```

---

## 5. 标签接口

### GET /api/tags

获取所有标签（按名称排序）。

权限：公开

成功响应 `200 OK`：
```json
[
  {
    "id": 1,
    "name": "Rust",
    "slug": "rust",
    "created_at": "2024-01-01T00:00:00"
  }
]
```

---

### POST /api/tags

创建标签。

权限：管理员

请求体：
```json
{
  "name": "Rust"
}
```

`slug` 由 name 自动生成。

成功响应 `201 Created`：返回 Tag 对象。

---

### DELETE /api/tags/{id}

删除标签。

权限：管理员

成功响应 `200 OK`：
```json
{
  "message": "标签已删除"
}
```

---

## 6. 评论接口

### GET /api/posts/{id}/comments

获取文章的评论列表。

权限：公开

可见性规则：
- 未登录用户：只能看到 `status="approved"` 的评论
- 已登录用户：看到已审核的 + 自己的待审核评论
- 管理员：看到所有评论

成功响应 `200 OK`：
```json
[
  {
    "id": 1,
    "content": "Great post!",
    "user": { "id": 2, "username": "reader", ... },
    "parent_id": null,
    "status": "approved",
    "created_at": "2024-01-02T00:00:00"
  },
  {
    "id": 2,
    "content": "Thanks!",
    "user": { "id": 1, "username": "admin", ... },
    "parent_id": 1,
    "status": "approved",
    "created_at": "2024-01-02T01:00:00"
  }
]
```

---

### POST /api/posts/{id}/comments

发表评论。

权限：已认证

请求体：
```json
{
  "content": "This is a comment",  // 必填，自动清理 HTML
  "parent_id": null                // 可选，回复某条评论
}
```

评论默认状态为 `pending`，需管理员审核。

内容安全：通过 `ammonia::clean()` 清理 HTML 标签，防止 XSS。

成功响应 `201 Created`：返回 CommentResponse。

---

### PUT /api/comments/{id}/approve

审核通过评论。

权限：管理员

成功响应 `200 OK`：
```json
{
  "message": "评论已通过"
}
```

---

### PUT /api/comments/{id}/reject

审核拒绝评论。

权限：管理员

成功响应 `200 OK`：
```json
{
  "message": "评论已拒绝"
}
```

---

### DELETE /api/comments/{id}

删除评论。

权限：管理员

成功响应 `200 OK`：
```json
{
  "message": "评论已删除"
}
```

---

### GET /api/admin/comments

管理员获取所有评论（分页）。

权限：管理员

查询参数：
| 参数 | 类型 | 默认值 |
|------|------|--------|
| `page` | i64 | 1 |
| `per_page` | i64 | 20 |

成功响应 `200 OK`：
```json
{
  "comments": [ ... ],
  "total": 100,
  "page": 1,
  "per_page": 20
}
```

---

## 7. 管理后台接口

### GET /api/admin/stats

获取仪表盘统计数据。

权限：管理员

成功响应 `200 OK`：
```json
{
  "total_users": 100,
  "total_posts": 50,
  "total_published_posts": 45,
  "total_comments": 200,
  "pending_comments": 10,
  "total_views": 5000,
  "recent_posts": [
    {
      "id": 50,
      "title": "Latest Post",
      "status": "published",
      "view_count": 120,
      "created_at": "2024-06-01T00:00:00"
    }
  ]
}
```

`recent_posts` 返回最近 5 篇文章。

---

### GET /api/admin/configs

获取所有站点配置。

权限：管理员

成功响应 `200 OK`：
```json
[
  {
    "id": 1,
    "key": "site_name",
    "value": "RustBlog",
    "updated_at": "2024-01-01T00:00:00"
  },
  {
    "id": 2,
    "key": "site_description",
    "value": "A blog powered by Rust",
    "updated_at": "2024-01-01T00:00:00"
  }
]
```

---

### PUT /api/admin/configs

批量更新站点配置。

权限：管理员

请求体：
```json
{
  "configs": [
    { "key": "site_name", "value": "My New Blog" },
    { "key": "site_description", "value": "Updated description" }
  ]
}
```

成功响应 `200 OK`：返回更新后的所有配置列表。

---

## 8. SSR 页面路由

以下路由返回服务端渲染的 HTML 页面（非 JSON API）：

| 路径 | 说明 |
|------|------|
| `GET /` | 博客首页，文章列表 |
| `GET /post/{slug}` | 文章详情页 |
| `GET /search` | 搜索页面 |
| `GET /login` | 登录页面 |
| `GET /register` | 注册页面 |
| `GET /admin/` | 管理后台 SPA（Nginx 直接提供静态文件） |
