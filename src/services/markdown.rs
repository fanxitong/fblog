//! Markdown 渲染服务。
//!
//! 详情接口与静态预渲染共用这里的渲染逻辑，确保前台看到的 HTML 一致。
//! 所有 HTML 都经过 `ammonia` 白名单消毒，避免文章里的脚本被执行。

use pulldown_cmark::{html, Event, HeadingLevel, Options, Parser, TagEnd};

use crate::dtos::posts::TocItem;

/// 生成 Markdown 的解析选项：表格、脚注、任务列表、删除线。
fn parser_options() -> Options {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options
}

/// 转义 HTML 文本，供标题锚点替换使用。
fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// 把 Markdown 渲染成消毒后的 HTML，并为标题注入锚点 id。
pub fn render_html(markdown: &str) -> String {
    let parser = Parser::new_ext(markdown, parser_options());
    let mut raw = String::new();
    html::push_html(&mut raw, parser);
    // 默认白名单只保留安全标签与属性，去掉 script / on* 事件等。
    let mut clean = ammonia::clean(&raw);
    // pulldown-cmark 默认不输出标题 id，这里按目录项补上，保证 TOC 可以跳转。
    for item in extract_toc(markdown) {
        let title = escape_html(&item.text);
        let from = format!("<h{level}>{title}</h{level}>", level = item.level);
        let to = format!(
            "<h{level} id=\"{id}\">{title}</h{level}>",
            level = item.level,
            id = item.id
        );
        clean = clean.replacen(&from, &to, 1);
    }
    clean
}

/// 把任意文本转成 URL 安全的锚点 id，保留中文字符。
pub fn slugify(text: &str) -> String {
    let mut result = String::new();
    let mut pending_dash = false;
    for ch in text.chars() {
        if ch.is_alphanumeric() {
            if pending_dash && !result.is_empty() {
                result.push('-');
            }
            pending_dash = false;
            for lower in ch.to_lowercase() {
                result.push(lower);
            }
        } else {
            pending_dash = true;
        }
    }
    result
}

/// 提取标题目录，供文章详情页侧边栏使用。
pub fn extract_toc(markdown: &str) -> Vec<TocItem> {
    let mut items = Vec::new();
    let mut in_heading = false;
    let mut level = 0;
    let mut text = String::new();

    for event in Parser::new_ext(markdown, parser_options()) {
        match event {
            Event::Start(pulldown_cmark::Tag::Heading { level: l, .. }) => {
                in_heading = true;
                // HeadingLevel 没有实现 From<HeadingLevel> for u8，这里显式映射。
                level = match l {
                    HeadingLevel::H1 => 1,
                    HeadingLevel::H2 => 2,
                    HeadingLevel::H3 => 3,
                    HeadingLevel::H4 => 4,
                    HeadingLevel::H5 => 5,
                    HeadingLevel::H6 => 6,
                };
                text.clear();
            }
            Event::End(TagEnd::Heading(_)) => {
                if in_heading && !text.trim().is_empty() {
                    let title = text.trim().to_string();
                    items.push(TocItem {
                        id: slugify(&title),
                        text: title,
                        level,
                    });
                }
                in_heading = false;
            }
            Event::Text(part) | Event::Code(part) if in_heading => text.push_str(&part),
            _ => {}
        }
    }
    items
}

/// 提取纯文本摘要：跳过标题、引用与代码块标记，取前 `max_chars` 个字符。
pub fn extract_excerpt(markdown: &str, max_chars: usize) -> String {
    let mut parts = Vec::new();
    for line in markdown.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || trimmed.starts_with('#')
            || trimmed.starts_with('>')
            || trimmed.starts_with("```")
        {
            continue;
        }
        parts.push(trimmed);
        if parts.join(" ").chars().count() >= max_chars {
            break;
        }
    }
    let joined = parts.join(" ");
    if joined.chars().count() <= max_chars {
        return joined;
    }
    let short: String = joined.chars().take(max_chars).collect();
    format!("{short}…")
}
