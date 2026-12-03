//! 从 `contents/` 导入 Markdown 文件到 SQLite。

use std::path::Path;

use loco_rs::prelude::*;

use crate::services::content_io;

/// `cargo loco task import [dir:contents] [overwrite_sync:true]`
pub struct Import;

#[async_trait]
impl Task for Import {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "import".to_string(),
            detail: "从 Markdown 文件导入文章".to_string(),
        }
    }

    async fn run(&self, ctx: &AppContext, vars: &task::Vars) -> Result<()> {
        let dir = Path::new(vars.cli_arg("dir").unwrap_or("contents"));
        let overwrite_sync = vars.cli_arg("overwrite_sync").unwrap_or("false") == "true";
        let summary = content_io::import_dir(&ctx.db, dir, overwrite_sync).await?;
        tracing::info!(
            created = summary.created,
            updated = summary.updated,
            failed = summary.failed.len(),
            "导入完成"
        );
        for error in summary.failed {
            tracing::warn!(%error, "导入失败");
        }
        Ok(())
    }
}
