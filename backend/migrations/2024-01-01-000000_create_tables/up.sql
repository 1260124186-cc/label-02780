-- RustBlog Database Schema

-- 用户表
CREATE TABLE users (
    id SERIAL PRIMARY KEY,
    username VARCHAR(50) UNIQUE NOT NULL,
    email VARCHAR(100) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    role VARCHAR(20) NOT NULL DEFAULT 'user',
    avatar VARCHAR(255),
    bio TEXT,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

-- 分类表
CREATE TABLE categories (
    id SERIAL PRIMARY KEY,
    name VARCHAR(50) UNIQUE NOT NULL,
    slug VARCHAR(50) UNIQUE NOT NULL,
    description TEXT,
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

-- 标签表
CREATE TABLE tags (
    id SERIAL PRIMARY KEY,
    name VARCHAR(50) UNIQUE NOT NULL,
    slug VARCHAR(50) UNIQUE NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

-- 文章表
CREATE TABLE posts (
    id SERIAL PRIMARY KEY,
    title VARCHAR(200) NOT NULL,
    slug VARCHAR(200) UNIQUE NOT NULL,
    content TEXT NOT NULL,
    html_content TEXT NOT NULL DEFAULT '',
    excerpt VARCHAR(500),
    cover_image VARCHAR(255),
    author_id INTEGER NOT NULL REFERENCES users(id),
    category_id INTEGER REFERENCES categories(id),
    status VARCHAR(20) NOT NULL DEFAULT 'draft',
    view_count INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    published_at TIMESTAMP
);

-- 文章标签关联表
CREATE TABLE post_tags (
    post_id INTEGER NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (post_id, tag_id)
);

-- 评论表
CREATE TABLE comments (
    id SERIAL PRIMARY KEY,
    content TEXT NOT NULL,
    post_id INTEGER NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    user_id INTEGER NOT NULL REFERENCES users(id),
    parent_id INTEGER REFERENCES comments(id),
    status VARCHAR(20) NOT NULL DEFAULT 'pending',
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

-- 站点配置表
CREATE TABLE site_configs (
    id SERIAL PRIMARY KEY,
    key VARCHAR(100) UNIQUE NOT NULL,
    value TEXT NOT NULL,
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

-- 索引
CREATE INDEX idx_posts_author_id ON posts(author_id);
CREATE INDEX idx_posts_category_id ON posts(category_id);
CREATE INDEX idx_posts_status ON posts(status);
CREATE INDEX idx_posts_slug ON posts(slug);
CREATE INDEX idx_posts_published_at ON posts(published_at);
CREATE INDEX idx_comments_post_id ON comments(post_id);
CREATE INDEX idx_comments_user_id ON comments(user_id);
CREATE INDEX idx_comments_status ON comments(status);

-- 默认管理员 (密码: admin123)
INSERT INTO users (username, email, password_hash, role) VALUES
('admin', 'admin@rustblog.com', '$2b$12$iYMqejBztF1bESWfr7b9DORMq6beqVdAeR4BRv39C/s6BxRYLlYGm', 'admin');

-- 测试普通用户 (密码: user123)
INSERT INTO users (username, email, password_hash, role) VALUES
('zhangsan', 'zhangsan@example.com', '$2b$12$iYMqejBztF1bESWfr7b9DORMq6beqVdAeR4BRv39C/s6BxRYLlYGm', 'user'),
('lisi', 'lisi@example.com', '$2b$12$iYMqejBztF1bESWfr7b9DORMq6beqVdAeR4BRv39C/s6BxRYLlYGm', 'user');

-- 默认站点配置
INSERT INTO site_configs (key, value) VALUES
('site_name', 'RustBlog'),
('site_description', '一个使用 Rust 构建的博客系统'),
('site_keywords', 'rust,博客,编程'),
('allow_registration', 'true'),
('comments_need_approval', 'true');

-- 默认分类
INSERT INTO categories (name, slug, description) VALUES
('未分类', 'uncategorized', '默认分类'),
('技术', 'tech', '技术相关文章'),
('生活', 'life', '生活随笔'),
('教程', 'tutorial', '学习教程');

-- 默认标签
INSERT INTO tags (name, slug) VALUES
('Rust', 'rust'),
('Web', 'web'),
('编程', 'programming'),
('后端', 'backend'),
('前端', 'frontend'),
('数据库', 'database');

-- 测试文章
INSERT INTO posts (title, slug, content, html_content, excerpt, author_id, category_id, status, view_count, published_at) VALUES
(
    'Rust 入门指南：从零开始学习系统编程',
    'rust-getting-started',
    '## 为什么选择 Rust？

Rust 是一门注重安全、并发和性能的系统编程语言。它在没有垃圾回收的情况下保证内存安全，使其成为构建高性能应用的理想选择。

### 安装 Rust

使用 rustup 安装 Rust 是最简单的方式：

```bash
curl --proto ''=https'' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Hello World

创建你的第一个 Rust 程序：

```rust
fn main() {
    println!("Hello, World!");
}
```

### 所有权系统

Rust 最独特的特性是所有权系统。每个值都有一个所有者，当所有者离开作用域时，值会被自动释放。

```rust
let s1 = String::from("hello");
let s2 = s1; // s1 的所有权转移给了 s2
// println!("{}", s1); // 编译错误！s1 已经无效
```

### 总结

Rust 的学习曲线虽然陡峭，但一旦掌握，你将获得编写安全、高效代码的能力。',
    '<h2>为什么选择 Rust？</h2><p>Rust 是一门注重安全、并发和性能的系统编程语言。它在没有垃圾回收的情况下保证内存安全，使其成为构建高性能应用的理想选择。</p><h3>安装 Rust</h3><p>使用 rustup 安装 Rust 是最简单的方式：</p><pre><code>curl --proto ''=https'' --tlsv1.2 -sSf https://sh.rustup.rs | sh</code></pre><h3>Hello World</h3><p>创建你的第一个 Rust 程序：</p><pre><code>fn main() { println!("Hello, World!"); }</code></pre><h3>所有权系统</h3><p>Rust 最独特的特性是所有权系统。</p><h3>总结</h3><p>Rust 的学习曲线虽然陡峭，但一旦掌握，你将获得编写安全、高效代码的能力。</p>',
    'Rust 是一门注重安全、并发和性能的系统编程语言。本文将带你从零开始学习 Rust 的基础知识，包括安装、Hello World 和所有权系统。',
    1, 2, 'published', 128, NOW()
),
(
    '使用 Actix-web 构建 RESTful API',
    'actix-web-restful-api',
    '## Actix-web 简介

Actix-web 是 Rust 生态中最流行的 Web 框架之一，以其出色的性能和类型安全著称。

### 创建项目

```bash
cargo new my-api
cd my-api
```

在 `Cargo.toml` 中添加依赖：

```toml
[dependencies]
actix-web = "4"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

### 定义路由

```rust
use actix_web::{web, App, HttpServer, HttpResponse};

async fn hello() -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({
        "message": "Hello, World!"
    }))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .route("/hello", web::get().to(hello))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
```

### 错误处理

Actix-web 提供了灵活的错误处理机制，可以自定义错误响应格式。

### 总结

Actix-web 是构建高性能 Rust Web 服务的绝佳选择。',
    '<h2>Actix-web 简介</h2><p>Actix-web 是 Rust 生态中最流行的 Web 框架之一，以其出色的性能和类型安全著称。</p><h3>创建项目</h3><pre><code>cargo new my-api</code></pre><h3>定义路由</h3><p>使用 Actix-web 定义 RESTful 路由非常简洁。</p><h3>总结</h3><p>Actix-web 是构建高性能 Rust Web 服务的绝佳选择。</p>',
    'Actix-web 是 Rust 生态中最流行的 Web 框架之一。本文介绍如何使用 Actix-web 构建 RESTful API，包括项目创建、路由定义和错误处理。',
    1, 2, 'published', 86, NOW()
),
(
    'PostgreSQL 数据库优化实践',
    'postgresql-optimization',
    '## 数据库性能优化

PostgreSQL 是一个功能强大的开源关系数据库。本文分享一些常用的优化技巧。

### 索引优化

合理使用索引是提升查询性能的关键：

```sql
-- 为常用查询字段创建索引
CREATE INDEX idx_posts_status ON posts(status);
CREATE INDEX idx_posts_created_at ON posts(created_at DESC);

-- 复合索引
CREATE INDEX idx_posts_status_created ON posts(status, created_at DESC);
```

### 查询优化

使用 EXPLAIN ANALYZE 分析查询计划：

```sql
EXPLAIN ANALYZE SELECT * FROM posts WHERE status = ''published'' ORDER BY created_at DESC LIMIT 10;
```

### 连接池配置

使用连接池可以显著减少数据库连接开销。在 Rust 中推荐使用 r2d2 或 deadpool。

### 总结

数据库优化是一个持续的过程，需要根据实际业务场景不断调整。',
    '<h2>数据库性能优化</h2><p>PostgreSQL 是一个功能强大的开源关系数据库。本文分享一些常用的优化技巧。</p><h3>索引优化</h3><p>合理使用索引是提升查询性能的关键。</p><h3>查询优化</h3><p>使用 EXPLAIN ANALYZE 分析查询计划。</p><h3>连接池配置</h3><p>使用连接池可以显著减少数据库连接开销。</p><h3>总结</h3><p>数据库优化是一个持续的过程。</p>',
    'PostgreSQL 是一个功能强大的开源关系数据库。本文分享索引优化、查询优化和连接池配置等常用的数据库优化技巧。',
    1, 2, 'published', 65, NOW()
),
(
    '前端开发中的 CSS 布局技巧',
    'css-layout-tips',
    '## 现代 CSS 布局

现代 CSS 提供了强大的布局工具，让页面布局变得更加简单和灵活。

### Flexbox 布局

Flexbox 是一维布局的最佳选择：

```css
.container {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 1rem;
}
```

### Grid 布局

CSS Grid 适合二维布局：

```css
.grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 2rem;
}
```

### 响应式设计

使用媒体查询实现响应式布局：

```css
@media (max-width: 768px) {
    .grid {
        grid-template-columns: 1fr;
    }
}
```

### 总结

掌握 Flexbox 和 Grid 布局，可以轻松应对各种页面布局需求。',
    '<h2>现代 CSS 布局</h2><p>现代 CSS 提供了强大的布局工具，让页面布局变得更加简单和灵活。</p><h3>Flexbox 布局</h3><p>Flexbox 是一维布局的最佳选择。</p><h3>Grid 布局</h3><p>CSS Grid 适合二维布局。</p><h3>响应式设计</h3><p>使用媒体查询实现响应式布局。</p><h3>总结</h3><p>掌握 Flexbox 和 Grid 布局，可以轻松应对各种页面布局需求。</p>',
    '现代 CSS 提供了强大的布局工具。本文介绍 Flexbox、Grid 布局和响应式设计等实用的 CSS 布局技巧。',
    2, 2, 'published', 42, NOW()
),
(
    '周末徒步记录：探索城市周边的自然风光',
    'weekend-hiking',
    '## 一次说走就走的徒步

上周末天气晴朗，约了几个朋友一起去城市周边的山里徒步。

### 准备工作

- 舒适的徒步鞋
- 足够的饮用水
- 简单的干粮和水果
- 防晒霜和帽子

### 沿途风景

山路两旁绿树成荫，偶尔能听到鸟鸣声。走到半山腰时，回头望去，整个城市尽收眼底。

### 山顶的风景

经过两个小时的攀登，终于到达了山顶。站在山顶，微风拂面，远处的山峦层层叠叠，美不胜收。

### 感悟

在忙碌的工作之余，偶尔走进大自然，放松身心，是一件非常惬意的事情。希望以后能有更多这样的机会。',
    '<h2>一次说走就走的徒步</h2><p>上周末天气晴朗，约了几个朋友一起去城市周边的山里徒步。</p><h3>准备工作</h3><ul><li>舒适的徒步鞋</li><li>足够的饮用水</li><li>简单的干粮和水果</li><li>防晒霜和帽子</li></ul><h3>沿途风景</h3><p>山路两旁绿树成荫，偶尔能听到鸟鸣声。</p><h3>山顶的风景</h3><p>经过两个小时的攀登，终于到达了山顶。</p><h3>感悟</h3><p>在忙碌的工作之余，偶尔走进大自然，放松身心，是一件非常惬意的事情。</p>',
    '上周末天气晴朗，约了几个朋友一起去城市周边的山里徒步。山路两旁绿树成荫，山顶风景美不胜收。',
    3, 3, 'published', 35, NOW()
),
(
    'Docker 容器化部署指南',
    'docker-deployment-guide',
    '## Docker 部署实践

Docker 让应用部署变得简单而一致。本文介绍如何使用 Docker 部署 Web 应用。

### Dockerfile 编写

```dockerfile
FROM rust:1.75 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
COPY --from=builder /app/target/release/myapp /usr/local/bin/
CMD ["myapp"]
```

### Docker Compose

使用 docker-compose 编排多个服务：

```yaml
version: "3.8"
services:
  app:
    build: .
    ports:
      - "8080:8080"
    depends_on:
      - db
  db:
    image: postgres:15-alpine
    environment:
      POSTGRES_DB: mydb
      POSTGRES_PASSWORD: secret
```

### 总结

Docker 是现代应用部署的标配工具，掌握它能大大提升开发和运维效率。',
    '<h2>Docker 部署实践</h2><p>Docker 让应用部署变得简单而一致。</p><h3>Dockerfile 编写</h3><p>多阶段构建可以减小镜像体积。</p><h3>Docker Compose</h3><p>使用 docker-compose 编排多个服务。</p><h3>总结</h3><p>Docker 是现代应用部署的标配工具。</p>',
    'Docker 让应用部署变得简单而一致。本文介绍 Dockerfile 编写、Docker Compose 编排等容器化部署实践。',
    1, 4, 'published', 53, NOW()
);

-- 文章标签关联
INSERT INTO post_tags (post_id, tag_id) VALUES
(1, 1), (1, 3),
(2, 1), (2, 2), (2, 4),
(3, 4), (3, 6),
(4, 2), (4, 5),
(5, 3),
(6, 1), (6, 4);

-- 测试评论
INSERT INTO comments (content, post_id, user_id, status, created_at) VALUES
('写得很好，Rust 的所有权系统确实是最难理解的部分，但也是最精妙的设计。', 1, 2, 'approved', NOW() - INTERVAL '2 days'),
('请问有推荐的 Rust 学习资源吗？', 1, 3, 'approved', NOW() - INTERVAL '1 day'),
('Actix-web 的性能确实很强，我们团队已经在生产环境使用了。', 2, 2, 'approved', NOW() - INTERVAL '3 days'),
('能不能出一篇关于中间件的教程？', 2, 3, 'pending', NOW() - INTERVAL '12 hours'),
('索引优化这部分讲得很清楚，收藏了！', 3, 2, 'approved', NOW() - INTERVAL '1 day'),
('风景真美，下次也想去试试！', 5, 2, 'approved', NOW() - INTERVAL '6 hours'),
('Docker 多阶段构建确实能大幅减小镜像体积。', 6, 3, 'approved', NOW() - INTERVAL '4 hours');
