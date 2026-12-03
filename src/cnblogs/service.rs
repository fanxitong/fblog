//! 博客园同步客户端。
//!
//! 协议要点（与 fans 项目一致）：
//! - Markdown 文章必须带 `[Markdown]` 分类，否则正文会被当作普通 HTML 显示；
//! - `description` 传原始 Markdown，不要预先转成 HTML；
//! - `editPost` 是完全替换，所以始终用本地文章构造完整请求体。

use std::collections::BTreeMap;

use xmlrpc::Value;

use crate::settings::CnblogsSettings;

/// 同步到博客园所需的最小文章数据。使用拥有所有权的 String，便于跨线程传递。
pub struct SyncInput {
    /// 文章标题。
    pub title: String,
    /// Markdown 正文原文。
    pub body: String,
    /// 标签名称列表，提交为博客园关键词。
    pub tags: Vec<String>,
    /// 已同步的博客园文章 ID；为空时新建，非空时更新。
    pub post_id: Option<String>,
}

/// 判断同步是否已在配置中启用。默认关闭，避免本地开发误触发外部发布。
pub fn enabled(settings: &CnblogsSettings) -> bool {
    settings.enabled
}

/// 调用 MetaWeblog API 新建或更新文章，返回博客园文章 ID。
///
/// # Errors
/// 同步被关闭、缺少凭据、网络失败或返回结果不符合预期时返回中文错误。
pub fn sync(settings: &CnblogsSettings, input: &SyncInput) -> Result<String, String> {
    if !enabled(settings) {
        return Err("博客园同步未启用".to_string());
    }
    if settings.endpoint.is_empty() || settings.username.is_empty() || settings.token.is_empty() {
        return Err("博客园凭据未配置完整".to_string());
    }

    // newPost 的第一个参数是 blogId；editPost 的第一个参数是已有 postId。
    let mut request = match &input.post_id {
        Some(post_id) => xmlrpc::Request::new("metaWeblog.editPost").arg(post_id.as_str()),
        None => xmlrpc::Request::new("metaWeblog.newPost").arg(settings.blog_id.as_str()),
    };
    request = request
        .arg(settings.username.as_str())
        .arg(settings.token.as_str());

    let mut article = BTreeMap::new();
    article.insert("title".to_string(), Value::from(input.title.as_str()));
    // 正文必须是原始 Markdown；博客园根据 [Markdown] 分类自行渲染。
    article.insert("description".to_string(), Value::from(input.body.as_str()));
    article.insert(
        "categories".to_string(),
        Value::Array(vec![Value::from("[Markdown]")]),
    );
    article.insert(
        "mt_keywords".to_string(),
        Value::from(input.tags.join(",").as_str()),
    );

    // 最后一个参数 true 表示直接发布，而不是保存为草稿。
    request = request.arg(Value::Struct(article)).arg(true);

    let result = request
        .call_url(&settings.endpoint)
        .map_err(|error| format!("博客园接口调用失败：{error}"))?;

    result
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| "博客园返回结果中缺少文章 ID".to_string())
}
