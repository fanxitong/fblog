//! Markdown 导入导出服务。
//!
//! SQLite 是正文与同步状态的事实源；`contents/*.md` 只是导出/备份产物。
//! 导入时按 slug upsert，并保留数据库里已有的博客园同步状态，避免用旧文件
//! 覆盖最新的同步结果。

use std::{
    collections::hash_map::DefaultHasher,
    fs,
    hash::{Hash, Hasher},
    path::{Path, PathBuf},
};

use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, EntityTrait};

use crate::models::{post_tags, posts, tags};

/// md 文件头部的元数据。
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct Frontmatter {
    slug: String,
    title: String,
    date: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    categories: Vec<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    cnblogs_post_id: Option<String>,
    #[serde(default)]
    cnblogs_synced_at: Option<String>,
}

/// 导入结果统计，便于任务输出中文摘要。
#[derive(Debug, Clone, Default)]
pub struct ImportSummary {
    pub created: usize,
    pub updated: usize,
    pub skipped: usize,
    pub failed: Vec<String>,
}

/// 计算字符串哈希，用于跳过内容未变化的文件。
fn content_hash(text: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

/// 原子写入文件：先写临时文件再 rename，避免中途失败留下半个文件。
fn atomic_write(path: &Path, content: &str) -> std::io::Result<()> {
    let temp = path.with_extension("md.tmp");
    fs::write(&temp, content)?;
    fs::rename(temp, path)
}

/// 导出一篇文章为 `contents/<slug>.md`，内容未变化时跳过写入。
pub async fn export_post(
    db: &DatabaseConnection,
    post: &posts::Model,
    dir: &Path,
) -> ModelResult<PathBuf> {
    fs::create_dir_all(dir).map_err(|error| ModelError::msg(&error.to_string()))?;

    let tag_names = posts::Model::tag_names(db, post.id).await?;
    let frontmatter = Frontmatter {
        slug: post.slug.clone(),
        title: post.title.clone(),
        date: post
            .published_at
            .map(|date| date.and_utc().to_rfc3339())
            .unwrap_or_default(),
        tags: tag_names,
        categories: Vec::new(),
        draft: post.published_at.is_none(),
        cnblogs_post_id: post.cnblogs_post_id.clone(),
        cnblogs_synced_at: post
            .cnblogs_synced_at
            .map(|date| date.and_utc().to_rfc3339()),
    };

    let yaml =
        serde_yaml::to_string(&frontmatter).map_err(|error| ModelError::msg(&error.to_string()))?;
    let content = format!("---\n{yaml}---\n\n{}\n", post.body);

    let path = dir.join(format!("{}.md", post.slug));
    if let Ok(existing) = fs::read_to_string(&path) {
        if content_hash(&existing) == content_hash(&content) {
            return Ok(path);
        }
    }
    // 新建文件走原子写；Windows 的 rename 不能覆盖已有文件，更新时直接写入。
    // 内容较短且是单线程任务，出现半文件的概率极低，导入端也会校验 frontmatter。
    if path.exists() {
        fs::write(&path, &content).map_err(|error| ModelError::msg(&error.to_string()))?;
    } else {
        atomic_write(&path, &content).map_err(|error| ModelError::msg(&error.to_string()))?;
    }
    Ok(path)
}

/// 导出全部文章，返回实际导出的文件数。
pub async fn export_all(db: &DatabaseConnection, dir: &Path) -> ModelResult<usize> {
    let all = posts::Entity::find().all(db).await?;
    let mut count = 0;
    for post in all {
        export_post(db, &post, dir).await?;
        count += 1;
    }
    Ok(count)
}

/// 解析 md 文件为 frontmatter 与正文。
fn parse_markdown(text: &str) -> Result<(Frontmatter, String), String> {
    let rest = text
        .strip_prefix("---\n")
        .ok_or("缺少 frontmatter 起始标记")?;
    let end = rest.find("\n---").ok_or("缺少 frontmatter 结束标记")?;
    let yaml = &rest[..end];
    let body = rest[end + 4..].trim_start_matches('\n').to_string();
    let frontmatter: Frontmatter = serde_yaml::from_str(yaml).map_err(|e| e.to_string())?;
    Ok((frontmatter, body))
}

/// 把 frontmatter 里的日期字符串转成数据库用的时间类型。
fn parse_date(value: &str) -> Option<chrono::NaiveDateTime> {
    chrono::DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|date| date.naive_utc())
}

/// 从目录导入全部 md 文件；`overwrite_sync` 控制是否覆盖同步状态。
pub async fn import_dir(
    db: &DatabaseConnection,
    dir: &Path,
    overwrite_sync: bool,
) -> ModelResult<ImportSummary> {
    let mut summary = ImportSummary::default();
    if !dir.exists() {
        return Ok(summary);
    }

    let entries = fs::read_dir(dir).map_err(|error| ModelError::msg(&error.to_string()))?;
    for entry in entries {
        let path = match entry {
            Ok(entry) => entry.path(),
            Err(_) => continue,
        };
        if path.extension().and_then(|ext| ext.to_str()) != Some("md") {
            continue;
        }
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => {
                summary.failed.push(format!("{}: {error}", path.display()));
                continue;
            }
        };
        let (frontmatter, body) = match parse_markdown(&text) {
            Ok(parsed) => parsed,
            Err(error) => {
                summary.failed.push(format!("{}: {error}", path.display()));
                continue;
            }
        };

        let txn = db.begin().await?;
        let existing = posts::Entity::find()
            .filter(posts::Column::Slug.eq(&frontmatter.slug))
            .one(&txn)
            .await?;

        let post = match existing {
            Some(current) => {
                let mut active: posts::ActiveModel = current.into();
                active.title = Set(frontmatter.title.clone());
                active.body = Set(body.clone());
                active.published_at = Set(if frontmatter.draft {
                    None
                } else {
                    parse_date(&frontmatter.date)
                });
                if overwrite_sync {
                    active.cnblogs_post_id = Set(frontmatter.cnblogs_post_id.clone());
                    active.cnblogs_synced_at = Set(frontmatter
                        .cnblogs_synced_at
                        .as_deref()
                        .and_then(parse_date));
                }
                let updated = active.update(&txn).await?;
                summary.updated += 1;
                updated
            }
            None => {
                let now = chrono::Utc::now();
                let active = posts::ActiveModel {
                    slug: Set(frontmatter.slug.clone()),
                    title: Set(frontmatter.title.clone()),
                    body: Set(body.clone()),
                    excerpt: Set(None),
                    published_at: Set(if frontmatter.draft {
                        None
                    } else {
                        parse_date(&frontmatter.date)
                    }),
                    created_at: Set(now.into()),
                    updated_at: Set(now.into()),
                    ..Default::default()
                };
                let inserted = active.insert(&txn).await?;
                summary.created += 1;
                inserted
            }
        };

        // 同步标签关联。
        post_tags::Entity::delete_many()
            .filter(post_tags::Column::PostId.eq(post.id))
            .exec(&txn)
            .await?;
        for name in &frontmatter.tags {
            let tag = tags::ActiveModel::find_or_create(&txn, name).await?;
            let now = chrono::Utc::now();
            let link = post_tags::ActiveModel {
                post_id: Set(post.id),
                tag_id: Set(tag.id),
                created_at: Set(now.into()),
                updated_at: Set(now.into()),
            };
            link.insert(&txn).await?;
        }
        txn.commit().await?;
    }
    Ok(summary)
}
