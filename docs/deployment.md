# RustBlog 部署与运维文档

## 1. 环境要求

### 1.1 Docker 部署（推荐）

| 依赖 | 最低版本 |
|------|---------|
| Docker | 20.10+ |
| Docker Compose | 2.0+ |

### 1.2 本地开发

| 依赖 | 最低版本 | 说明 |
|------|---------|------|
| Rust | 2021 Edition | 通过 rustup 安装 |
| PostgreSQL | 15+ | 数据库 |
| Diesel CLI | 2.x | 数据库迁移工具 |

---

## 2. 快速部署（Docker Compose）

### 2.1 一键启动

```bash
# 克隆项目
git clone <repo-url>
cd label-02780

# 启动所有服务
docker-compose up -d

# 查看服务状态
docker-compose ps
```

启动后访问：
- 博客前台：http://localhost:8081
- 管理后台：http://localhost:8081/admin/
- API 接口：http://localhost:8081/api/

### 2.2 服务组成

```
docker-compose.yml
├── db           PostgreSQL 15 (Alpine)     端口 5435:5432
├── backend      Rust Actix-web 应用        内部端口 8080
└── frontend-admin  Nginx + SPA 静态文件    端口 8081:80
```

启动顺序：`db`（健康检查通过）→ `backend` → `frontend-admin`

### 2.3 默认账号

| 角色 | 用户名 | 密码 | 邮箱 |
|------|--------|------|------|
| 管理员 | admin | admin123 | admin@rustblog.com |
| 普通用户 | zhangsan | user123 | zhangsan@example.com |
| 普通用户 | lisi | user123 | lisi@example.com |

### 2.4 常用命令

```bash
# 查看日志
docker-compose logs -f backend
docker-compose logs -f db

# 重启后端
docker-compose restart backend

# 重新构建并启动
docker-compose up -d --build

# 停止所有服务
docker-compose down

# 停止并清除数据卷（会删除数据库数据）
docker-compose down -v
```

---

## 3. 环境变量配置

### 3.1 完整配置项

| 变量 | 必填 | 默认值 | 说明 |
|------|------|--------|------|
| `SERVER_HOST` | 否 | `127.0.0.1` | 服务监听地址，Docker 中应设为 `0.0.0.0` |
| `SERVER_PORT` | 否 | `8080` | 服务监听端口 |
| `DATABASE_URL` | 是 | 无 | PostgreSQL 连接串 |
| `JWT_SECRET` | 是 | 无 | JWT 签名密钥，生产环境务必修改 |
| `JWT_EXPIRATION_HOURS` | 否 | `24` | Token 默认有效期（小时） |
| `JWT_REMEMBER_ME_DAYS` | 否 | `7` | 记住我 Token 有效期（天） |
| `RUST_LOG` | 否 | 无 | 日志级别，如 `rust_blog=info,actix_web=info` |
| `SITE_NAME` | 否 | `RustBlog` | 站点名称 |
| `SITE_URL` | 否 | `http://localhost:8080` | 站点 URL |

### 3.2 本地开发配置

复制 `.env.example` 为 `.env`：

```bash
cd backend
cp .env.example .env
```

编辑 `.env` 文件：
```env
SERVER_HOST=127.0.0.1
SERVER_PORT=8080
DATABASE_URL=postgres://rustblog:rustblog123@localhost:5432/rustblog
JWT_SECRET=your-super-secret-jwt-key-change-in-production
JWT_EXPIRATION_HOURS=24
JWT_REMEMBER_ME_DAYS=7
RUST_LOG=rust_blog=debug,actix_web=info
SITE_NAME=RustBlog
SITE_URL=http://localhost:8080
```

### 3.3 生产环境配置建议

```env
SERVER_HOST=0.0.0.0
SERVER_PORT=8080
DATABASE_URL=postgres://user:strong_password@db-host:5432/rustblog
JWT_SECRET=<随机生成的 64 字符密钥>
JWT_EXPIRATION_HOURS=24
JWT_REMEMBER_ME_DAYS=7
RUST_LOG=rust_blog=info,actix_web=warn
SITE_NAME=你的博客名称
SITE_URL=https://yourdomain.com
```

生成随机 JWT 密钥：
```bash
openssl rand -base64 48
```

---

## 4. 本地开发

### 4.1 安装依赖

```bash
# 安装 Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 安装 Diesel CLI（仅 PostgreSQL 支持）
cargo install diesel_cli --no-default-features --features postgres

# 安装 PostgreSQL（macOS）
brew install postgresql@15
brew services start postgresql@15
```

### 4.2 初始化数据库

```bash
# 创建数据库
createdb rustblog

# 运行迁移（创建表结构 + 初始数据）
cd backend
diesel migration run

# 或者直接执行 SQL
psql -d rustblog -f migrations/2024-01-01-000000_create_tables/up.sql
```

### 4.3 启动开发服务器

```bash
cd backend
cargo run
```

服务启动后访问 http://localhost:8080。

### 4.4 运行测试

```bash
cd backend

# 运行所有测试
cargo test

# 运行特定测试文件
cargo test --test auth_tests
cargo test --test e2e_tests

# 显示测试输出
cargo test -- --nocapture

# 运行特定测试函数
cargo test test_e2e_register_login_flow
```

测试需要一个可用的 PostgreSQL 数据库，默认连接：
```
postgres://rustblog:rustblog123@localhost:5432/rustblog_test
```

可通过 `TEST_DATABASE_URL` 环境变量覆盖。

---

## 5. Docker 镜像构建

### 5.1 后端镜像

采用多阶段构建，优化镜像体积：

```
Stage 1: rust:slim-bookworm (构建)
  ├── 安装 libpq-dev（PostgreSQL 客户端库）
  ├── 先编译依赖（利用 Docker 层缓存）
  └── 编译应用（release 模式）

Stage 2: debian:bookworm-slim (运行)
  ├── 仅安装 libpq5 运行时库
  ├── 复制编译好的二进制文件
  ├── 复制 templates/ 和 static/ 目录
  └── 暴露 8080 端口
```

构建验证：自动检查二进制文件大小 > 1MB，防止空编译。

### 5.2 前端镜像

基于 `nginx:1.25-alpine`：
- 替换默认 Nginx 配置
- 将 SPA 静态文件复制到 `/usr/share/nginx/html/admin/`
- 配置反向代理规则

---

## 6. 数据库管理

### 6.1 数据库迁移

迁移文件位于 `backend/migrations/`：

```
migrations/
└── 2024-01-01-000000_create_tables/
    ├── up.sql    # 创建表结构 + 初始数据
    └── down.sql  # 回滚（删除所有表）
```

```bash
# 运行迁移
diesel migration run

# 回滚迁移
diesel migration revert

# 重新运行迁移
diesel migration redo
```

### 6.2 初始数据

`up.sql` 自动创建：
- 1 个管理员账号 + 2 个测试用户
- 5 条站点配置
- 4 个默认分类（未分类、技术、生活、教程）
- 6 个默认标签（Rust、Web、编程、后端、前端、数据库）
- 6 篇测试文章（含标签关联）
- 7 条测试评论

### 6.3 数据库索引

已创建的索引：

| 索引 | 表 | 字段 | 用途 |
|------|---|------|------|
| `idx_posts_author_id` | posts | author_id | 按作者查询文章 |
| `idx_posts_category_id` | posts | category_id | 按分类查询文章 |
| `idx_posts_status` | posts | status | 按状态筛选文章 |
| `idx_posts_slug` | posts | slug | 通过 slug 获取文章 |
| `idx_posts_published_at` | posts | published_at | 按发布时间排序 |
| `idx_comments_post_id` | comments | post_id | 获取文章评论 |
| `idx_comments_user_id` | comments | user_id | 获取用户评论 |
| `idx_comments_status` | comments | status | 按状态筛选评论 |

### 6.4 数据库备份与恢复

```bash
# 备份（Docker 环境）
docker-compose exec db pg_dump -U rustblog rustblog > backup.sql

# 恢复
docker-compose exec -T db psql -U rustblog rustblog < backup.sql

# 本地环境备份
pg_dump -U rustblog rustblog > backup.sql
```

---

## 7. 日志与监控

### 7.1 日志配置

通过 `RUST_LOG` 环境变量控制日志级别：

```bash
# 开发环境（详细日志）
RUST_LOG=rust_blog=debug,actix_web=info

# 生产环境（精简日志）
RUST_LOG=rust_blog=info,actix_web=warn

# 调试数据库查询
RUST_LOG=rust_blog=debug,diesel=debug
```

日志格式由 `tracing-subscriber` 提供，包含时间戳、级别、模块路径。

### 7.2 请求日志

Actix-web 的 `Logger` 中间件记录每个 HTTP 请求：
```
INFO  actix_web::middleware::logger > 127.0.0.1 "GET /api/posts HTTP/1.1" 200 1234 "-" "Mozilla/5.0" 0.005
```

`tracing-actix-web` 提供结构化的请求追踪。

### 7.3 Docker 日志查看

```bash
# 实时查看后端日志
docker-compose logs -f backend

# 查看最近 100 行
docker-compose logs --tail=100 backend

# 查看所有服务日志
docker-compose logs -f
```

---

## 8. 生产环境部署清单

### 8.1 安全检查

- [ ] 修改 `JWT_SECRET` 为随机强密钥
- [ ] 修改数据库密码（不使用默认的 `rustblog123`）
- [ ] 修改默认管理员密码
- [ ] 确认 `SITE_URL` 设置为实际域名
- [ ] 配置 HTTPS（在 Nginx 或负载均衡器层）
- [ ] 限制数据库端口（不对外暴露 5435）
- [ ] 设置日志级别为 `info` 或 `warn`

### 8.2 性能优化

- [ ] 后端使用 `--release` 编译（Dockerfile 已配置）
- [ ] Nginx 启用 Gzip 压缩（已配置）
- [ ] 静态资源设置缓存头（已配置 7 天）
- [ ] 数据库连接池大小根据负载调整（默认 10）
- [ ] 考虑添加 Redis 缓存热点数据

### 8.3 高可用建议

- 数据库使用主从复制
- 后端服务多实例部署 + 负载均衡
- 使用外部对象存储（如 S3）存储上传文件
- 配置数据库自动备份（每日）
- 设置健康检查和告警

---

## 9. 故障排查

### 9.1 常见问题

| 问题 | 原因 | 解决方案 |
|------|------|---------|
| 后端启动失败 "DATABASE_URL must be set" | 缺少环境变量 | 检查 `.env` 文件或 docker-compose 环境变量 |
| 数据库连接失败 | 数据库未启动或连接串错误 | `docker-compose logs db` 检查数据库状态 |
| 502 Bad Gateway | 后端服务未就绪 | 等待后端启动完成，检查 `docker-compose logs backend` |
| 登录返回 401 | 密码错误或用户不存在 | 确认使用正确的默认账号密码 |
| 页面样式丢失 | 静态文件路径错误 | 检查 Nginx 配置中 `/static/` 代理规则 |
| 管理后台空白 | SPA 文件未正确复制 | 检查 `frontend-admin/public/` 目录内容 |

### 9.2 调试命令

```bash
# 检查容器状态
docker-compose ps

# 进入后端容器
docker-compose exec backend bash

# 进入数据库
docker-compose exec db psql -U rustblog -d rustblog

# 检查数据库表
docker-compose exec db psql -U rustblog -d rustblog -c "\dt"

# 检查用户数据
docker-compose exec db psql -U rustblog -d rustblog -c "SELECT id, username, role FROM users;"

# 测试 API
curl http://localhost:8081/api/posts
curl -X POST http://localhost:8081/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username_or_email":"admin","password":"admin123"}'
```
