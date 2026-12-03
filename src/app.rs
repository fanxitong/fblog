use std::path::Path;

use async_trait::async_trait;
use loco_rs::{
    app::{AppContext, Hooks, Initializer},
    bgworker::{BackgroundWorker, Queue},
    boot::{create_app, BootResult, StartMode},
    config::Config,
    controller::AppRoutes,
    environment::Environment,
    task::Tasks,
    Result,
};
use migration::Migrator;

#[allow(unused_imports)]
use crate::{controllers, tasks, workers::downloader::DownloadWorker};

/// Loco 应用入口：集中登记路由、任务、后台 worker 与生命周期钩子。
pub struct App;

#[async_trait]
impl Hooks for App {
    fn app_name() -> &'static str {
        env!("CARGO_CRATE_NAME")
    }

    fn app_version() -> String {
        format!(
            "{} ({})",
            env!("CARGO_PKG_VERSION"),
            option_env!("BUILD_SHA")
                .or(option_env!("GITHUB_SHA"))
                .unwrap_or("dev")
        )
    }

    async fn boot(
        mode: StartMode,
        environment: &Environment,
        config: Config,
    ) -> Result<BootResult> {
        // 启用 with-db 后必须把迁移注册器传给 create_app。
        create_app::<Self, Migrator>(mode, environment, config).await
    }

    async fn initializers(_ctx: &AppContext) -> Result<Vec<Box<dyn Initializer>>> {
        Ok(vec![])
    }

    fn routes(_ctx: &AppContext) -> AppRoutes {
        // API 统一挂在 /api，其余路径交给静态中间件的前端 SPA。
        AppRoutes::with_default_routes()
            .prefix("/api")
            .add_route(controllers::home::routes())
            .add_route(controllers::posts::routes())
            .add_route(controllers::site::routes())
            .add_route(controllers::admin::routes())
    }

    async fn connect_workers(ctx: &AppContext, queue: &Queue) -> Result<()> {
        queue.register(DownloadWorker::build(ctx)).await?;
        Ok(())
    }

    #[allow(unused_variables)]
    fn register_tasks(tasks: &mut Tasks) {
        // 任务在此登记；生成器会写入标记，不要删除。
        crate::tasks::register(tasks);
    }

    /// 测试环境清空数据表时调用；本项目不需要额外清理。
    async fn truncate(_ctx: &AppContext) -> Result<()> {
        Ok(())
    }

    /// 数据库种子数据入口；暂时没有需要预置的数据。
    async fn seed(_ctx: &AppContext, _base: &Path) -> Result<()> {
        Ok(())
    }
}
