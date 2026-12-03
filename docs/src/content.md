# 内容写作与导入导出

## 工作流选择

有两种写作方式，最终都会落到 SQLite：

1. **后台编辑器（推荐）**：访问 `/admin/editor/:slug?`，填写标题、slug、标签与 Markdown 正文，保存草稿或发布。
2. **本地 Markdown 文件**：编辑 `contents/<slug>.md`，然后运行导入任务。适合批量迁移、版本控制和离线写作。

无论哪种方式，发布前都要确认 slug 唯一且符合 `[a-z0-9-]`。slug 同时决定详情页 URL 和导出文件名。

Docker 部署时这些任务通过 `vp run export`、`vp run import` 与 `vp run publish slug:<slug>` 调用；Docker 相关编排脚本位于 `builder/docker/`。

## 导出

导出全部文章：

```sh
cargo loco task export
```

导出单篇：

```sh
cargo loco task export slug:hello-loco
```

指定其他目录：

```sh
cargo loco task export dir:contents
```

导出逻辑位于 `src/services/content_io.rs`：从数据库读取文章与标签，生成带 YAML frontmatter 的 Markdown。内容未变化时会跳过写入；新建文件先写 `<slug>.md.tmp` 再 rename。发布时是否自动导出由 `settings.content.auto_export` 控制：开发环境为 `false`，生产环境为 `true`。

## 导入

```sh
cargo loco task import
```

指定目录：

```sh
cargo loco task import dir:contents
```

用文件中的同步字段覆盖数据库状态：

```sh
cargo loco task import overwrite_sync:true
```

导入器按 slug upsert，更新标题、正文、发布日期与标签。默认不覆盖 `cnblogs_post_id`、`cnblogs_synced_at` 与 `cnblogs_sync_error`，因为同步状态以数据库为准。只有显式传入 `overwrite_sync:true` 才会覆盖。

导入结果会输出 `created`、`updated` 和 `failed` 统计；格式错误的 frontmatter 会被计入失败列表，不会中断其他文件。

> 当前导入任务不支持 `--dry-run`。如需演练，请先复制 `contents/` 到临时目录，再用 `dir:` 参数导入到临时数据库。

## 后台按钮

管理端提供以下入口：

- 保存草稿或更新文章；
- 发布并同步博客园；
- 导出单篇 Markdown；
- 从 `contents/` 导入全部 Markdown；
- 重新生成静态页。

这些按钮调用的管理 API 与 CLI 任务复用同一套服务，不会绕过数据库的规则。

## 正文渲染

Markdown 渲染在服务端完成：`pulldown-cmark` 生成 HTML，`ammonia` 按白名单消毒，随后提取标题生成目录。前端详情接口拿到的是消毒后的 HTML 与原始 Markdown，因此 `v-html` 只用于服务端已处理的内容。

摘要优先使用数据库中的 `excerpt`；为空时从正文提取前若干字符，用于列表、meta description 和预渲染页面。
