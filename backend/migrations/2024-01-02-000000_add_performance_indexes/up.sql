-- 性能优化索引
-- 解决已识别的查询性能瓶颈

-- 1. 文章列表查询复合索引（status + created_at DESC）
-- 覆盖最常见的查询模式：按状态筛选 + 按时间倒序排列
CREATE INDEX idx_posts_status_created_at ON posts(status, created_at DESC);

-- 2. 文章搜索优化：GIN 索引支持全文搜索
-- 替代 ILIKE '%keyword%' 的全表扫描，大幅提升搜索性能
CREATE INDEX idx_posts_title_trgm ON posts USING gin (title gin_trgm_ops);
CREATE INDEX idx_posts_content_trgm ON posts USING gin (content gin_trgm_ops);

-- 注意：GIN trigram 索引需要先启用 pg_trgm 扩展
-- 如果扩展不可用，上面两个索引会创建失败，不影响其他索引

-- 3. 评论查询复合索引（post_id + status + created_at）
-- 覆盖评论列表的常见查询模式
CREATE INDEX idx_comments_post_status ON comments(post_id, status, created_at ASC);

-- 4. 评论按创建时间排序索引
CREATE INDEX idx_comments_created_at_desc ON comments(created_at DESC);

-- 5. post_tags 反向索引（tag_id → post_id）
-- 优化按标签筛选文章的查询
CREATE INDEX idx_post_tags_tag_id ON post_tags(tag_id);

-- 6. 用户表创建时间索引（用户列表分页）
CREATE INDEX idx_users_created_at_desc ON users(created_at DESC);

-- 7. 文章作者+状态复合索引（管理员按作者筛选）
CREATE INDEX idx_posts_author_status ON posts(author_id, status);
