//! 文章公开接口：列表、详情、标签、归档。

use loco_rs::prelude::*;
use serde::Deserialize;

use crate::{
    dtos::{
        common::Page,
        posts::{ArchiveItem, PostSummary, TagInfo},
    },
    models::{posts, tags},
};

/// 列表查询参数；缺省值在这里统一处理，避免处理器里散落默认值。
#[derive(Debug, Deserialize)]
struct ListQuery {
    #[serde(default)]
    page: Option<u64>,
    #[serde(default)]
    per_page: Option<u64>,
    #[serde(default)]
    tag: Option<String>,
    #[serde(default)]
    q: Option<String>,
}

/// 文章列表；只返回已发布文章。
#[debug_handler]
async fn list(State(ctx): State<AppContext>, Query(params): Query<ListQuery>) -> Result<Response> {
    let page = params.page.filter(|value| *value > 0).unwrap_or(1);
    let per_page = params
        .per_page
        .filter(|value| *value > 0 && *value <= 100)
        .unwrap_or(10);

    let (found, total) = posts::Model::published_page(
        &ctx.db,
        page,
        per_page,
        params.tag.as_deref(),
        params.q.as_deref(),
    )
    .await?;
    let mut items = Vec::new();
    for post in &found {
        items.push(post.to_summary(&ctx.db).await?);
    }
    format::json(Page {
        items,
        page,
        per_page,
        total,
    })
}

/// 文章详情：正文 HTML 已由服务端消毒。
#[debug_handler]
async fn show(Path(slug): Path<String>, State(ctx): State<AppContext>) -> Result<Response> {
    let post = posts::Model::find_by_slug(&ctx.db, &slug).await?;
    if post.published_at.is_none() {
        return not_found();
    }
    format::json(post.to_detail(&ctx.db).await?)
}

/// 标签云：附带每个标签的文章数。
#[debug_handler]
async fn tag_list(State(ctx): State<AppContext>) -> Result<Response> {
    let found = tags::Model::with_counts(&ctx.db).await?;
    let items: Vec<TagInfo> = found
        .into_iter()
        .map(|(tag, count)| TagInfo {
            name: tag.name,
            slug: tag.slug,
            count,
        })
        .collect();
    format::json(items)
}

/// 按年月归档已发布文章。
#[debug_handler]
async fn archive(State(ctx): State<AppContext>) -> Result<Response> {
    let found = posts::Model::all_published(&ctx.db).await?;
    let mut groups: Vec<(String, Vec<PostSummary>)> = Vec::new();
    for post in found {
        let month = post
            .published_at
            .map(|date| date.format("%Y-%m").to_string())
            .unwrap_or_default();
        let summary = post.to_summary(&ctx.db).await?;
        if let Some((_, items)) = groups.iter_mut().find(|(key, _)| key == &month) {
            items.push(summary);
        } else {
            groups.push((month, vec![summary]));
        }
    }
    let items: Vec<ArchiveItem> = groups
        .into_iter()
        .map(|(month, posts)| ArchiveItem { month, posts })
        .collect();
    format::json(items)
}

/// 登记文章公开路由。
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/posts")
        .add("/", get(list))
        .add("/{slug}", get(show))
        .nest("/tags", Routes::new().add("/", get(tag_list)))
        .nest("/archive", Routes::new().add("/", get(archive)))
}
