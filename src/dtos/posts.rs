//! 文章、标签、站点与后台请求的 DTO。

use serde::{Deserialize, Serialize};

/// 文章列表项。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostSummary {
    pub slug: String,
    pub title: String,
    pub excerpt: String,
    pub date: String,
    pub tags: Vec<String>,
    pub published: bool,
}

/// 文章详情：正文 HTML 由服务端消毒后生成。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostDetail {
    pub slug: String,
    pub title: String,
    pub html: String,
    pub raw: String,
    pub date: String,
    pub tags: Vec<String>,
    pub toc: Vec<TocItem>,
    pub cnblogs_url: Option<String>,
}

/// 目录项。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TocItem {
    pub text: String,
    pub id: String,
    pub level: u8,
}

/// 标签及文章数。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagInfo {
    pub name: String,
    pub slug: String,
    pub count: u64,
}

/// 归档项。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchiveItem {
    pub month: String,
    pub posts: Vec<PostSummary>,
}

/// 站点信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SiteInfo {
    pub title: String,
    pub description: String,
    pub base_url: String,
}

/// 管理端文章视图（含草稿与同步状态）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminPost {
    pub slug: String,
    pub title: String,
    pub body: String,
    pub tags: Vec<String>,
    pub published: bool,
    pub cnblogs_post_id: Option<String>,
    pub cnblogs_synced_at: Option<String>,
    pub cnblogs_sync_error: Option<String>,
    pub updated_at: String,
}

/// 登录请求。
#[derive(Debug, Clone, Deserialize)]
pub struct LoginRequest {
    pub password: String,
}

/// 新建或更新文章的请求体。
#[derive(Debug, Clone, Deserialize)]
pub struct PostWriteRequest {
    pub slug: String,
    pub title: String,
    #[serde(default)]
    pub excerpt: Option<String>,
    pub body: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub published: bool,
}

/// 从 md 导入的请求体。
#[derive(Debug, Clone, Deserialize)]
pub struct ImportRequest {
    /// 是否覆盖数据库里已有的博客园同步状态。
    #[serde(default)]
    pub overwrite_sync: bool,
}
