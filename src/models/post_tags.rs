//! 文章与标签的关联实体；查询入口在 posts 与 tags 模型上。

use sea_orm::{ActiveModelBehavior, ConnectionTrait, DbErr};

pub use super::_entities::post_tags::{self, ActiveModel, Column, Entity, Model};

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    /// 更新关联记录时自动刷新 `updated_at`。
    async fn before_save<C>(self, _db: &C, insert: bool) -> std::result::Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        if !insert && self.updated_at.is_unchanged() {
            let mut this = self;
            this.updated_at = sea_orm::ActiveValue::Set(chrono::Utc::now().into());
            Ok(this)
        } else {
            Ok(self)
        }
    }
}
