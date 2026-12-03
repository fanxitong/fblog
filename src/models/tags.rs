//! 标签模型：把中文标签名转成唯一 slug，避免重复标签。

use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, ColumnTrait, QueryFilter};

pub use super::_entities::tags::{self, ActiveModel, Column, Entity, Model};

/// 标签领域逻辑。
impl Model {
    /// 按 slug 查找标签。
    pub async fn find_by_slug<C>(db: &C, slug: &str) -> ModelResult<Self>
    where
        C: ConnectionTrait,
    {
        Entity::find()
            .filter(tags::Column::Slug.eq(slug))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// 统计每个标签关联的文章数，供标签云展示。
    pub async fn with_counts(db: &DatabaseConnection) -> ModelResult<Vec<(Self, u64)>> {
        let all = Entity::find()
            .order_by_asc(tags::Column::Name)
            .all(db)
            .await?;
        let mut result = Vec::new();
        for tag in all {
            let count = tag.find_related(super::posts::Entity).count(db).await?;
            result.push((tag, count));
        }
        Ok(result)
    }
}

impl ActiveModel {
    /// 查找或创建标签。名称相同（按 slug 判断）时复用已有记录。
    pub async fn find_or_create<C>(db: &C, name: &str) -> ModelResult<Model>
    where
        C: ConnectionTrait,
    {
        let slug = crate::services::markdown::slugify(name);
        if let Ok(existing) = Model::find_by_slug(db, &slug).await {
            return Ok(existing);
        }

        let now = chrono::Utc::now();
        let active = Self {
            name: Set(name.trim().to_string()),
            slug: Set(slug),
            created_at: Set(now.into()),
            updated_at: Set(now.into()),
            ..Default::default()
        };
        Ok(active.insert(db).await?)
    }
}

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    /// 更新时自动刷新 `updated_at`。
    async fn before_save<C>(self, db: &C, insert: bool) -> std::result::Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        if !insert && self.updated_at.is_unchanged() {
            let mut this = self;
            this.updated_at = Set(chrono::Utc::now().into());
            Ok(this)
        } else {
            let _ = db;
            Ok(self)
        }
    }
}
