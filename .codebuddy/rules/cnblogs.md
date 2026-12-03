---
description: 博客园 MetaWeblog 同步流程与凭据处理；实现或修改同步功能时参考
alwaysApply: false
enabled: true
---

# 博客园同步

- 复用 `../fans/src/services/cnblogs.rs` 的 `xmlrpc` 写法：`SyncInput { title, body, tags, post_id }`、`xmlrpc::Request`、`Value::Struct(BTreeMap)`。
- `categories` 首项固定 `[Markdown]`，`description` 传原始 Markdown（不要转成 HTML），标签放 `mt_keywords` 并用逗号分隔，末参 `true` 表示直接发布。
- 有 `cnblogs_post_id` 走 `metaWeblog.editPost`，否则走 `metaWeblog.newPost`。`editPost` 是完全替换，始终以本地文章构造完整请求体；不要用 `getPost` 返回的 HTML 作为基底，否则会丢 Markdown 格式。
- `xmlrpc` 是阻塞调用，Loco 异步处理器中用 `tokio::task::spawn_blocking` 包裹。
- 成功写回 `cnblogs_post_id` 与 `cnblogs_synced_at`；失败写回 `cnblogs_sync_error`，便于后台重试。
- 凭据（endpoint / username / token）只通过 `config/*.yaml` 的 `settings:` 与 `get_env` 注入，禁止硬编码；`sync_enabled` 默认关闭。
