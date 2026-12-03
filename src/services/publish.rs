//! 发布与同步服务：CLI 任务和后台按钮共用这里的逻辑。

use std::path::Path;

use loco_rs::prelude::*;

use crate::{
    cnblogs,
    models::posts,
    services::{content_io, prerender},
    settings::Settings,
};

/// 发布文章：标记已发布 → 同步博客园 → 按需导出 md → 重新预渲染静态页。
///
/// `dry_run` 为 true 时只做本地标记与预渲染，不调用外部接口。
pub async fn publish_and_sync(ctx: &AppContext, slug: &str, dry_run: bool) -> Result<()> {
    let settings = Settings::from_context(ctx)?;
    let post = posts::Model::find_by_slug(&ctx.db, slug).await?;
    let published = posts::ActiveModel::publish(&ctx.db, post.id).await?;

    if settings.cnblogs.enabled && !dry_run {
        let config = settings.cnblogs.clone();
        let tags = posts::Model::tag_names(&ctx.db, post.id).await?;
        let input = cnblogs::service::SyncInput {
            title: published.title.clone(),
            body: published.body.clone(),
            tags,
            post_id: published.cnblogs_post_id.clone(),
        };

        // XML-RPC 客户端是同步阻塞的，放到线程池避免阻塞请求。
        let result =
            tokio::task::spawn_blocking(move || cnblogs::service::sync(&config, &input)).await;
        match result {
            Ok(Ok(post_id)) => {
                posts::ActiveModel::record_sync(&ctx.db, post.id, Some(&post_id), None).await?;
                tracing::info!(slug, post_id, "博客园同步成功");
            }
            Ok(Err(error)) => {
                posts::ActiveModel::record_sync(&ctx.db, post.id, None, Some(&error)).await?;
                tracing::warn!(slug, %error, "博客园同步失败");
            }
            Err(error) => {
                let message = format!("同步任务异常：{error}");
                posts::ActiveModel::record_sync(&ctx.db, post.id, None, Some(&message)).await?;
                tracing::warn!(slug, %message, "博客园同步任务异常");
            }
        }
    }

    if settings.content.auto_export {
        content_io::export_post(&ctx.db, &published, Path::new("contents")).await?;
    }
    prerender::write_all(&ctx.db, &settings).await?;
    Ok(())
}
