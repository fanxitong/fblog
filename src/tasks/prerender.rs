//! 重新生成全部静态文章页与 sitemap/rss。

use loco_rs::prelude::*;

use crate::{services::prerender, settings::Settings};

/// `cargo loco task prerender`
pub struct Prerender;

#[async_trait]
impl Task for Prerender {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "prerender".to_string(),
            detail: "生成静态文章页、sitemap 与 rss".to_string(),
        }
    }

    async fn run(&self, ctx: &AppContext, _vars: &task::Vars) -> Result<()> {
        let settings = Settings::from_context(ctx)?;
        let count = prerender::write_all(&ctx.db, &settings).await?;
        tracing::info!(count, "静态页生成完成");
        Ok(())
    }
}
