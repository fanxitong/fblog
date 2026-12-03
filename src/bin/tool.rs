use fblog::app::App;
use loco_rs::cli;

#[tokio::main]
async fn main() -> loco_rs::Result<()> {
    // 工具入口同样使用数据库版 CLI。
    cli::main::<App, migration::Migrator>().await
}
