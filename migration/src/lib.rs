//! 数据库迁移入口。新增迁移由 `cargo loco generate model` 自动登记到这里。

pub use sea_orm_migration::prelude::*;

/// 迁移注册器：列表中的迁移按声明顺序执行。
mod m20261203_095639_posts;
mod m20261203_095840_tags;
mod m20261203_100004_post_tags;
pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261203_095639_posts::Migration),
            Box::new(m20261203_095840_tags::Migration),
            Box::new(m20261203_100004_post_tags::Migration),
            // inject-above：新的迁移由生成器插入到这一行之前。
        ]
    }
}
