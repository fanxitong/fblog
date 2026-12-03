# 持久化方案

## 事实源

SQLite 数据库 `storage/app/database.sqlite` 保存正文、标签、发布状态和博客园同步状态。`contents/<slug>.md` 是导出与备份产物，不是事实源。

直接修改 md 文件不会改变站点内容。要让修改生效，必须执行：

```sh
vp run import
```

需要指定参数时写成 `vp run import dir:contents overwrite_sync:true`。Docker 部署时导出与导入由 `builder/docker/deploy.js` 在挂载生产库的容器中执行。

## 表结构

| 表 | 字段 | 说明 |
|---|---|---|
| `posts` | `id` | 自增主键 |
| `posts` | `slug` | 唯一；详情页 URL 与导出文件名 |
| `posts` | `title` | 标题 |
| `posts` | `excerpt` | 可空摘要；为空时从正文提取 |
| `posts` | `body` | 原始 Markdown 正文 |
| `posts` | `published_at` | 可空；为空表示草稿 |
| `posts` | `cnblogs_post_id` | 博客园文章 ID |
| `posts` | `cnblogs_synced_at` | 最近一次成功同步时间 |
| `posts` | `cnblogs_sync_error` | 最近一次同步失败原因 |
| `tags` | `id` / `name` / `slug` | 标签名与 slug 均唯一 |
| `post_tags` | `post_id` / `tag_id` | 复合主键；级联删除 |

`posts` 与 `tags` 还包含 Loco 生成的 `created_at`、`updated_at`；`post_tags` 由 `create_join_table` 生成时间戳字段。slug 只允许小写字母、数字与连字符 `[a-z0-9-]`。

Loco 会为 SQLite 连接设置 WAL、`foreign_keys`、`busy_timeout` 等 PRAGMA，项目无需重复配置。开发环境 `auto_migrate: true`，生产环境 `auto_migrate: false`，需要显式执行 `cargo loco db migrate`。

## 迁移与实体

迁移文件位于 `migration/src/`，由 `cargo loco generate model` 生成后按需求调整。修改迁移后需要重新生成实体：

```sh
cargo loco db reset
cargo loco db migrate
cargo loco-tool db entities
```

`src/models/_entities/` 由生成器维护，禁止手改。领域逻辑写在 `src/models/posts.rs`、`src/models/tags.rs` 和 `src/models/post_tags.rs`。

## 导出文件格式

```markdown
---
slug: hello-loco
title: 你好，Loco
date: 2026-12-03T10:00:00+08:00
tags:
  - Rust
  - Loco
categories:
  - 技术
draft: false
cnblogs_post_id: "1234567"
cnblogs_synced_at: 2026-12-03T10:05:00+08:00
---

# 你好，Loco

正文 Markdown …
```

字段说明：

- `date` 使用 RFC 3339；草稿可为空串。
- `draft: true` 导入后 `published_at` 为空。
- `categories` 会被保留在 frontmatter 中，但博客园分类由同步客户端固定写入 `[Markdown]`。
- `cnblogs_*` 字段随导出保存，但默认导入时不会覆盖数据库里的值。

## 覆盖规则

`cargo loco task import` 按 slug upsert：

- 新 slug：创建文章并关联标签。
- 已存在 slug：更新标题、正文、发布日期与标签。
- 默认**保留**数据库中的 `cnblogs_post_id` 与 `cnblogs_synced_at`，因为同步状态以数据库为准。
- 只有显式传 `overwrite_sync:true` 才会用 frontmatter 中的同步字段覆盖数据库。

导出使用内容哈希跳过未变化文件，避免 Git 出现噪声 diff。新建文件采用临时文件 + rename 原子写；在 Windows 上更新已有文件时直接写入，原因是 `rename` 不能覆盖目标文件。

## 测试环境

`config/test.yaml` 使用 `sqlite::memory:`，并在每次测试时重建表。测试不依赖开发数据库，也不需要外部服务。
