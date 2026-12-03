//! `cargo loco task` 命令集中登记处。

use loco_rs::task::Tasks;

pub mod export;
pub mod hash_password;
pub mod import;
pub mod prerender;
pub mod publish;

/// 注册自定义任务。新增任务后必须在这里登记，否则 CLI 找不到。
pub fn register(tasks: &mut Tasks) {
    tasks.register(publish::Publish);
    tasks.register(export::Export);
    tasks.register(import::Import);
    tasks.register(prerender::Prerender);
    tasks.register(hash_password::HashPassword);
}
