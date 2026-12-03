# API 设计

所有业务接口都以 `/api` 为前缀。公开接口无需认证；管理接口需要 `fblog_admin` Cookie。

## 公开接口

| 方法 | 路径 | 说明 |
|---|---|---|
| GET | `/api/site` | 站点标题、描述与 `base_url` |
| GET | `/api/posts` | 已发布文章分页列表 |
| GET | `/api/posts/{slug}` | 文章详情；草稿返回 404 |
| GET | `/api/posts/tags` | 标签及文章数 |
| GET | `/api/posts/archive` | 按 `YYYY-MM` 分组的归档 |

列表查询参数：

| 参数 | 默认值 | 说明 |
|---|---|---|
| `page` | `1` | 页码；小于 1 时按 1 处理 |
| `per_page` | `10` | 每页条数；大于 100 时按 10 处理 |
| `tag` | 无 | 按标签 slug 过滤 |
| `q` | 无 | 按标题、正文或摘要关键词过滤 |

```sh
curl 'http://localhost:5150/api/posts?page=1&per_page=10&tag=rust&q=loco'
```

列表返回 `Page<PostSummary>`：

```json
{
  "items": [
    {
      "slug": "hello-loco",
      "title": "你好，Loco",
      "excerpt": "这是一篇示例文章",
      "date": "2026-12-03T10:00:00",
      "tags": ["Rust", "Loco"],
      "published": true
    }
  ],
  "page": 1,
  "per_page": 10,
  "total": 1
}
```

详情返回 `PostDetail`：`slug`、`title`、`html`、`raw`、`date`、`tags`、`toc`、`cnblogs_url`。其中 `html` 由服务端用 `pulldown-cmark` 渲染并经 `ammonia` 消毒，前端可直接用 `v-html` 展示。

## 管理接口

| 方法 | 路径 | 说明 |
|---|---|---|
| POST | `/api/admin/login` | 校验密码，写入 JWT Cookie |
| POST | `/api/admin/logout` | 清除 Cookie |
| GET | `/api/admin/posts` | 全部文章，含草稿与同步状态 |
| POST | `/api/admin/posts` | 新建或更新文章 |
| DELETE | `/api/admin/posts/{slug}` | 删除文章 |
| POST | `/api/admin/posts/{slug}/publish` | 发布并同步博客园 |
| POST | `/api/admin/posts/{slug}/export` | 导出单篇 Markdown |
| POST | `/api/admin/import` | 从 `contents/` 导入全部 Markdown |
| POST | `/api/admin/posts/{slug}/prerender` | 重新生成全部静态页 |

登录请求体：

```json
{ "password": "明文密码" }
```

保存文章请求体：

```json
{
  "slug": "my-post",
  "title": "文章标题",
  "excerpt": null,
  "body": "# 正文 Markdown",
  "tags": ["Rust"],
  "published": false
}
```

`published: false` 保存为草稿；发布请调用 publish 接口或 CLI 任务。导入请求体为 `{ "overwrite_sync": false }`，响应包含 `created`、`updated` 与 `failed` 列表。

> 当前预渲染接口的路径保留了 `{slug}` 占位，但处理器会重新生成**全部**静态页，与 slug 无关。前端用 `_` 作为占位值。

## 错误与认证

- 未登录访问管理接口返回 401。
- 未知 slug 或访问未发布文章返回 404。
- 密码错误返回 401，错误消息为「密码错误」。
- 其他错误由 Loco 统一转换为 JSON 错误响应。

前端请求封装位于 `webui/src/api/index.ts`，统一使用 `fetch` 并携带 `credentials: 'include'`，因此 Cookie 会自动随管理请求发送。
