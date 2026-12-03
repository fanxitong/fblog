//! 发布文章并同步博客园的 CLI 任务。

use loco_rs::prelude::*;

use crate::services::publish;

/// `cargo loco task publish slug:<slug> [dry_run:true]`
pub struct Publish;

#[async_trait]
impl Task for Publish {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "publish".to_string(),
            detail: "发布文章并同步到博客园".to_string(),
        }
    }

    async fn run(&self, ctx: &AppContext, vars: &task::Vars) -> Result<()> {
        let slug = vars
            .cli_arg("slug")
            .map_err(|_| loco_rs::Error::Message("缺少参数 slug:<文章 slug>".to_string()))?;
        let dry_run = vars.cli_arg("dry_run").unwrap_or("false") == "true";
        publish::publish_and_sync(ctx, slug, dry_run).await?;
        tracing::info!(slug, dry_run, "发布任务完成");
        Ok(())
    }
}
