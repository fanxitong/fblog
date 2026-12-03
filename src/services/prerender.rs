//! 静态文章页预渲染。
//!
//! `vp build` 会清空 `public/build`，因此必须在前端构建之后运行本任务。
//! 生成的静态页带完整 meta 信息，解决 SPA 首屏 SEO 问题。

use std::{fs, path::Path};

use loco_rs::prelude::*;

use crate::{models::posts, services::markdown, settings::Settings};

/// 转义 HTML 文本，避免标题进入 meta 标签时破坏结构。
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// 从前端 index.html 中提取带哈希的 script/link 标签，避免静态页引用不存在的固定文件名。
fn asset_tags() -> String {
    let index = fs::read_to_string("public/build/index.html").unwrap_or_default();
    index
        .lines()
        .filter(|line| line.contains("<script") || line.contains("rel=\"stylesheet\""))
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n")
}

/// 生成一篇文章的静态 HTML。
fn render_page(post: &posts::Model, html: &str, settings: &Settings, assets: &str) -> String {
    let title = format!("{} - {}", post.title, settings.site.title);
    let description = markdown::extract_excerpt(post.excerpt.as_deref().unwrap_or(&post.body), 160);
    let canonical = format!(
        "{}/posts/{}",
        settings.site.base_url.trim_end_matches('/'),
        post.slug
    );
    format!(
        r#"<!doctype html>
<html lang="zh-CN">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>{title}</title>
  <meta name="description" content="{description}">
  <meta property="og:title" content="{title}">
  <meta property="og:description" content="{description}">
  <meta property="og:type" content="article">
  <link rel="canonical" href="{canonical}">
  {assets}
</head>
<body>
  <div id="app">
    <article>
      <h1>{post_title}</h1>
      {body}
    </article>
  </div>
</body>
</html>
"#,
        title = escape(&title),
        description = escape(&description),
        canonical = escape(&canonical),
        post_title = escape(&post.title),
        body = html,
        assets = assets,
    )
}

/// 生成全部已发布文章的静态页，以及 sitemap 与 RSS。
pub async fn write_all(db: &DatabaseConnection, settings: &Settings) -> Result<usize> {
    let out_dir = Path::new("public/build");
    fs::create_dir_all(out_dir)?;
    let posts = posts::Model::all_published(db).await?;
    let assets = asset_tags();
    let mut urls = Vec::new();
    let mut rss_items = Vec::new();

    for post in posts {
        let html = markdown::render_html(&post.body);
        let page = render_page(&post, &html, settings, &assets);
        let dir = out_dir.join("posts").join(&post.slug);
        fs::create_dir_all(&dir)?;
        fs::write(dir.join("index.html"), page)?;

        let url = format!(
            "{}/posts/{}",
            settings.site.base_url.trim_end_matches('/'),
            post.slug
        );
        urls.push(format!(
            "  <url><loc>{}</loc><lastmod>{}</lastmod></url>",
            escape(&url),
            post.updated_at.date_naive()
        ));
        rss_items.push(format!(
            "    <item><title>{}</title><link>{}</link><guid>{}</guid></item>",
            escape(&post.title),
            escape(&url),
            escape(&url)
        ));
    }

    let sitemap = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{}\n</urlset>\n",
        urls.join("\n")
    );
    fs::write(out_dir.join("sitemap.xml"), sitemap)?;

    let rss = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<rss version=\"2.0\"><channel><title>{}</title><link>{}</link><description>{}</description>\n{}\n</channel></rss>\n",
        escape(&settings.site.title),
        escape(&settings.site.base_url),
        escape(&settings.site.description),
        rss_items.join("\n")
    );
    fs::write(out_dir.join("rss.xml"), rss)?;

    Ok(urls.len())
}
