use ammonia::clean;
use pulldown_cmark::{html, Options, Parser};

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
