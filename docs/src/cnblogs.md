# 博客园同步

## 配置

同步默认关闭。启用前需要在博客园 `i.cnblogs.com` → 设置 → MetaWeblog 生成**专用访问令牌**，不要使用登录密码。

| 配置项 | 环境变量 | 说明 |
|---|---|---|
| `settings.cnblogs.enabled` | `CNBLOGS_SYNC_ENABLED` | 是否启用，默认 `false` |
| `settings.cnblogs.endpoint` | `CNBLOGS_ENDPOINT` | `https://rpc.cnblogs.com/metaweblog/<博客名>` |
| `settings.cnblogs.blog_id` | `CNBLOGS_BLOG_ID` | MetaWeblog 的 blogId |
| `settings.cnblogs.username` | `CNBLOGS_USERNAME` | 博客园登录名 |
| `settings.cnblogs.token` | `CNBLOGS_TOKEN` | MetaWeblog 专用令牌 |

凭据只通过 `config/*.yaml` 的 `settings:` 块与 `get_env` 插值进入应用，禁止硬编码或写入日志。

## 发布命令

```sh
# 真正发布并同步
vp run publish slug:hello-loco

# 只做本地标记与预渲染，不调用博客园
vp run publish slug:hello-loco dry_run:true
```

Docker 部署时对应脚本位于 `builder/docker/`，发布仍由同一个 Loco 任务服务层执行。

后台「发布」按钮调用同一服务，但不提供 dry-run 开关。

## 协议要点

同步客户端位于 `src/cnblogs/service.rs`，使用 `xmlrpc::Request` 调用 MetaWeblog：

- 没有 `cnblogs_post_id` 时调用 `metaWeblog.newPost`，第一个参数是 `blogId`；
- 已有 `cnblogs_post_id` 时调用 `metaWeblog.editPost`，第一个参数是博客园文章 ID；
- `categories` 固定包含 `[Markdown]`，否则博客园会把正文当作普通 HTML；
- `description` 传**原始 Markdown**，不要预先转成 HTML；
- `mt_keywords` 传标签名，用逗号分隔；
- 最后一个参数为 `true`，表示直接发布而非保存草稿。

`editPost` 是完全替换操作。每次都必须用本地文章构造完整请求体，不能基于 `getPost` 返回的 HTML 再修改，否则 Markdown 格式会丢失。

## 结果回写

成功时把返回的文章 ID 写入 `cnblogs_post_id`，当前时间写入 `cnblogs_synced_at`，并清空 `cnblogs_sync_error`。失败时把错误写入 `cnblogs_sync_error`，不清除已有文章 ID，便于下次走 `editPost` 重试。

XML-RPC 客户端是同步阻塞的，服务层用 `tokio::task::spawn_blocking` 包裹，避免阻塞 Loco 的异步运行时。

## 安全检查清单

- 本地开发保持 `CNBLOGS_SYNC_ENABLED=false`；
- 第一次同步前用 `dry_run:true` 验证本地流程；
- 确认令牌是 MetaWeblog 专用令牌；
- 检查 `cnblogs_sync_error` 后再决定是否重试；
- 导出到 `contents/` 的同步字段仅作备份，默认导入不会覆盖数据库状态。
