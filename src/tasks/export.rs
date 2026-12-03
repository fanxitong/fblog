//! 把 SQLite 中的文章导出为 `contents/<slug>.md`。

use std::path::Path;

use loco_rs::prelude::*;

use crate::{models::posts, services::content_io};

/// `cargo loco task export [slug:<slug>] [dir:contents]`
pub struct Export;

#[async_trait]
impl Task for Export {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "export".to_string(),
            detail: "导出文章为 Markdown 文件".to_string(),
        }
    }

    async fn run(&self, ctx: &AppContext, vars: &task::Vars) -> Result<()> {
        let dir = Path::new(vars.cli_arg("dir").unwrap_or("contents"));
        let count = match vars.cli_arg("slug") {
            Ok(slug) => {
                let post = posts::Model::find_by_slug(&ctx.db, slug).await?;
                content_io::export_post(&ctx.db, &post, dir).await?;
                1
            }
            Err(_) => content_io::export_all(&ctx.db, dir).await?,
        };
        tracing::info!(count, dir = %dir.display(), "导出完成");
        Ok(())
    }
}
