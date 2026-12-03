use fblog::app::App;
use loco_rs::cli;

#[tokio::main]
async fn main() -> loco_rs::Result<()> {
    // 数据库版 CLI 需要同时提供应用与迁移注册器。
    cli::main::<App, migration::Migrator>().await
}
