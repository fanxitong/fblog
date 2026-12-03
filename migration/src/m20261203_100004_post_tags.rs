use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        // 文章与标签的多对多关联表；复合主键避免同一关系被重复插入。
        create_join_table(
            m,
            "post_tags",
            &[
                ("post_id", ColType::BigInteger),
                ("tag_id", ColType::BigInteger),
            ],
            &[("posts", "post_id"), ("tags", "tag_id")],
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "post_tags").await
    }
}
