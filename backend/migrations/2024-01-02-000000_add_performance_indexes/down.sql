-- 回滚性能优化索引
DROP INDEX IF EXISTS idx_posts_status_created_at;
DROP INDEX IF EXISTS idx_posts_title_trgm;
DROP INDEX IF EXISTS idx_posts_content_trgm;
DROP INDEX IF EXISTS idx_comments_post_status;
DROP INDEX IF EXISTS idx_comments_created_at_desc;
DROP INDEX IF EXISTS idx_post_tags_tag_id;
DROP INDEX IF EXISTS idx_users_created_at_desc;
DROP INDEX IF EXISTS idx_posts_author_status;
