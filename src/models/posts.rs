//! 文章模型：查询、写入、标签关联与博客园同步状态。

use loco_rs::prelude::*;
use sea_orm::{
    ActiveValue::Set, ColumnTrait, Condition, ConnectionTrait, DbErr, EntityTrait, QueryFilter,
    QueryOrder, TransactionTrait,
};

use crate::{
    dtos::posts::{AdminPost, PostDetail, PostSummary},
    services::markdown,
};

pub use super::_entities::posts::{self, ActiveModel, Column, Entity, Model};

/// 把发布时间格式化为 ISO 日期字符串；草稿用空字符串表示。
fn format_date(value: Option<chrono::NaiveDateTime>) -> String {
    value
        .map(|date| date.and_utc().to_rfc3339())
        .unwrap_or_default()
}

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    /// 更新记录时自动刷新 `updated_at`。
    async fn before_save<C>(self, _db: &C, insert: bool) -> std::result::Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        if !insert && self.updated_at.is_unchanged() {
            let mut this = self;
            this.updated_at = Set(chrono::Utc::now().into());
            Ok(this)
        } else {
            Ok(self)
        }
    }
}

/// 文章查询与转换逻辑。
impl Model {
    /// 按 slug 查找文章。
    pub async fn find_by_slug(db: &DatabaseConnection, slug: &str) -> ModelResult<Self> {
        Entity::find()
            .filter(posts::Column::Slug.eq(slug))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// 全部已发布文章，按发布时间倒序。
    pub async fn all_published(db: &DatabaseConnection) -> ModelResult<Vec<Self>> {
        Entity::find()
            .filter(posts::Column::PublishedAt.is_not_null())
            .order_by_desc(posts::Column::PublishedAt)
            .all(db)
            .await
            .map_err(Into::into)
    }

    /// 后台文章列表：包含草稿，按更新时间倒序。
    pub async fn all_for_admin(db: &DatabaseConnection) -> ModelResult<Vec<Self>> {
        Entity::find()
            .order_by_desc(posts::Column::UpdatedAt)
            .all(db)
            .await
            .map_err(Into::into)
    }

    /// 公开列表分页。标签筛选与关键词搜索在内存里完成：个人博客文章量小，
    /// 这样比拼接多表子查询更简单，也更容易人工 review。
    pub async fn published_page(
        db: &DatabaseConnection,
        page: u64,
        per_page: u64,
        tag: Option<&str>,
        keyword: Option<&str>,
    ) -> ModelResult<(Vec<Self>, u64)> {
        let mut found = Self::all_published(db).await?;

        if let Some(tag) = tag.filter(|value| !value.is_empty()) {
            let tag = tag.to_string();
            let mut filtered = Vec::new();
            for post in found {
                let names = Self::tag_names(db, post.id).await?;
                if names.iter().any(|name| name == &tag) {
                    filtered.push(post);
                }
            }
            found = filtered;
        }

        if let Some(keyword) = keyword.filter(|value| !value.is_empty()) {
            let keyword = keyword.to_string();
            found.retain(|post| {
                post.title.contains(&keyword)
                    || post.body.contains(&keyword)
                    || post
                        .excerpt
                        .as_deref()
                        .is_some_and(|text| text.contains(&keyword))
            });
        }

        let total = found.len() as u64;
        let start = page.saturating_sub(1).saturating_mul(per_page) as usize;
        let items = found
            .into_iter()
            .skip(start)
            .take(per_page as usize)
            .collect();
        Ok((items, total))
    }

    /// 取文章的标签名列表。
    pub async fn tag_names(db: &DatabaseConnection, post_id: i64) -> ModelResult<Vec<String>> {
        let entity = Entity::find_by_id(post_id)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)?;
        let tags = entity.find_related(super::tags::Entity).all(db).await?;
        Ok(tags.into_iter().map(|tag| tag.name).collect())
    }

    /// 转换为列表 DTO。
    pub async fn to_summary(&self, db: &DatabaseConnection) -> ModelResult<PostSummary> {
        Ok(PostSummary {
            slug: self.slug.clone(),
            title: self.title.clone(),
            excerpt: markdown::extract_excerpt(self.excerpt.as_deref().unwrap_or(&self.body), 140),
            date: format_date(self.published_at),
            tags: Self::tag_names(db, self.id).await?,
            published: self.published_at.is_some(),
        })
    }

    /// 转换为详情 DTO：正文在服务端渲染并消毒。
    pub async fn to_detail(&self, db: &DatabaseConnection) -> ModelResult<PostDetail> {
        Ok(PostDetail {
            slug: self.slug.clone(),
            title: self.title.clone(),
            html: markdown::render_html(&self.body),
            raw: self.body.clone(),
            date: format_date(self.published_at),
            tags: Self::tag_names(db, self.id).await?,
            toc: markdown::extract_toc(&self.body),
            cnblogs_url: self
                .cnblogs_post_id
                .as_ref()
                .map(|id| format!("https://www.cnblogs.com/-/p/{id}.html")),
        })
    }

    /// 转换为后台列表 DTO。
    pub async fn to_admin_post(&self, db: &DatabaseConnection) -> ModelResult<AdminPost> {
        Ok(AdminPost {
            slug: self.slug.clone(),
            title: self.title.clone(),
            body: self.body.clone(),
            tags: Self::tag_names(db, self.id).await?,
            published: self.published_at.is_some(),
            cnblogs_post_id: self.cnblogs_post_id.clone(),
            cnblogs_synced_at: self.cnblogs_synced_at.map(|date| format_date(Some(date))),
            cnblogs_sync_error: self.cnblogs_sync_error.clone(),
            updated_at: self.updated_at.to_rfc3339(),
        })
    }
}

/// 文章写入逻辑。
impl ActiveModel {
    /// 新建或按 slug 更新文章；同时同步标签关联。
    pub async fn save_from_input(
        db: &DatabaseConnection,
        input: &crate::dtos::posts::PostWriteRequest,
    ) -> ModelResult<Model> {
        let txn = db.begin().await?;
        let now = chrono::Utc::now();
        let published_at = input.published.then(|| chrono::Utc::now().naive_utc());

        let existing = Entity::find()
            .filter(posts::Column::Slug.eq(&input.slug))
            .one(&txn)
            .await?;

        let post = match existing {
            Some(current) => {
                let mut active: ActiveModel = current.into();
                active.title = Set(input.title.clone());
                active.excerpt = Set(input.excerpt.clone());
                active.body = Set(input.body.clone());
                active.published_at = Set(published_at);
                active.updated_at = Set(now.into());
                active.update(&txn).await?
            }
            None => {
                let active = Self {
                    slug: Set(input.slug.clone()),
                    title: Set(input.title.clone()),
                    excerpt: Set(input.excerpt.clone()),
                    body: Set(input.body.clone()),
                    published_at: Set(published_at),
                    created_at: Set(now.into()),
                    updated_at: Set(now.into()),
                    ..Default::default()
                };
                active.insert(&txn).await?
            }
        };

        // 标签关联采用「先删后插」：文章量小，语义简单且不会出现重复关系。
        super::post_tags::Entity::delete_many()
            .filter(super::post_tags::Column::PostId.eq(post.id))
            .exec(&txn)
            .await?;
        for name in &input.tags {
            let tag = super::tags::ActiveModel::find_or_create(&txn, name).await?;
            let link = super::post_tags::ActiveModel {
                post_id: Set(post.id),
                tag_id: Set(tag.id),
                created_at: Set(now.into()),
                updated_at: Set(now.into()),
            };
            link.insert(&txn).await?;
        }

        txn.commit().await?;
        Ok(post)
    }

    /// 把文章标记为已发布。
    pub async fn publish(db: &DatabaseConnection, id: i64) -> ModelResult<Model> {
        let entity = Entity::find_by_id(id)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)?;
        let mut active: ActiveModel = entity.into();
        active.published_at = Set(Some(chrono::Utc::now().naive_utc()));
        active.update(db).await.map_err(Into::into)
    }

    /// 记录博客园同步结果：成功时写 id 与时间，失败时写错误原因。
    pub async fn record_sync(
        db: &DatabaseConnection,
        id: i64,
        post_id: Option<&str>,
        error: Option<&str>,
    ) -> ModelResult<()> {
        let entity = Entity::find_by_id(id)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)?;
        let mut active: ActiveModel = entity.into();
        match post_id {
            Some(value) => {
                active.cnblogs_post_id = Set(Some(value.to_string()));
                active.cnblogs_synced_at = Set(Some(chrono::Utc::now().naive_utc()));
                active.cnblogs_sync_error = Set(None);
            }
            None => active.cnblogs_sync_error = Set(error.map(str::to_string)),
        }
        let _ = active.update(db).await?;
        Ok(())
    }
}

// 保留 Sea-ORM 的 Condition 导入，供后续扩展筛选条件使用。
#[allow(dead_code)]
fn _condition_placeholder() -> Condition {
    Condition::all()
}
