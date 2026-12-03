---
description: 文章 slug、frontmatter、SQLite 与 /contents 导入导出规范；处理文章存储或内容任务时参考
alwaysApply: false
enabled: true
---

# 内容规范

- SQLite 是正文、标签、发布状态与博客园同步状态的**唯一事实源**；`/contents/<slug>.md` 是导出/备份产物。
- slug 只允许 `[a-z0-9-]`，在 `posts` 表中唯一，用作详情页 URL 与导出文件名。
- 导出文件首部是 YAML frontmatter：`slug`、`title`、`date`、`tags`、`categories`、`draft`、`cnblogs_post_id`、`cnblogs_synced_at`。
- 导入按 slug upsert：已存在时更新标题/正文/日期/标签，但**保留**数据库中的 `cnblogs_*` 字段；只有显式 `--overwrite-sync` 才覆盖。
- 导出用临时文件 + rename 原子写，并用内容哈希跳过未变更文件，避免 Git 噪声 diff。
- 直接编辑 `/contents/` 下的 md 不会自动影响站点，必须运行 `cargo loco task import`。
