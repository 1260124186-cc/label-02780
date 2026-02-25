//! Markdown 处理工具模块
//!
//! 提供 Markdown 到 HTML 的安全渲染和文章摘要生成功能。

use ammonia::clean;
use pulldown_cmark::{html, Options, Parser};

/// 将 Markdown 文本渲染为安全的 HTML
///
/// 处理流程：
/// 1. 使用 pulldown-cmark 解析 Markdown（启用扩展语法）
/// 2. 生成原始 HTML
/// 3. 通过 ammonia::clean() 清理危险内容（XSS 防护）
///
/// 启用的 Markdown 扩展：
/// - 表格（`| col1 | col2 |`）
/// - 脚注（`[^1]`）
/// - 删除线（`~~text~~`）
/// - 任务列表（`- [x] done`）
///
/// ammonia 清理规则：
/// - 移除 `<script>` 标签和 `javascript:` 协议
/// - 移除事件属性（onclick、onerror 等）
/// - 保留安全标签（p、strong、a、img、table 等）
pub fn markdown_to_html(markdown: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);

    let parser = Parser::new_ext(markdown, options);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);

    clean(&html_output)
}

/// 从 Markdown 内容生成纯文本摘要
///
/// 算法：
/// 1. 过滤掉标题行（以 `#` 开头）和代码块标记（以 ``` 开头）和空行
/// 2. 将剩余行用空格连接成纯文本
/// 3. 如果文本长度超过 max_length，在最近的单词边界处截断
/// 4. 截断后追加 "..." 省略号
///
/// # Unicode 安全
/// 使用 `char_indices()` 而非字节切片，正确处理中文等多字节字符，
/// 避免在字符中间截断导致 panic。
pub fn generate_excerpt(content: &str, max_length: usize) -> String {
    let plain_text: String = content
        .lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("```") && !line.is_empty())
        .collect::<Vec<&str>>()
        .join(" ");

    if plain_text.len() <= max_length {
        plain_text
    } else {
        let truncated = &plain_text[..plain_text
            .char_indices()
            .take_while(|(i, _)| *i < max_length)
            .last()
            .map(|(i, c)| i + c.len_utf8())
            .unwrap_or(max_length)];
        if let Some(last_space) = truncated.rfind(' ') {
            format!("{}...", &truncated[..last_space])
        } else {
            format!("{}...", truncated)
        }
    }
}
