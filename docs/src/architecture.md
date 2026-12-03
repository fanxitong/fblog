# 架构设计

## 运行形态

```text
浏览器
  │
  ├── 开发期：Vite :5173 ── /api 代理 ──▶ Loco :5150
  │
  └── 生产期：Loco :5150 ── /api ───────▶ 控制器
                          └── 其余路径 ─▶ public/build/ 静态文件
```

生产环境只运行 Loco 单进程。SPA 的首页、标签页等由 `public/build/index.html` 兜底；文章详情页额外生成带 meta 信息的静态 HTML，用于改善搜索引擎抓取。

## Docker 运行形态

生产镜像分三段构建：Vite+ 官方镜像执行 `vp install --frozen-lockfile` 与 `vp build`；Rust 镜像编译 `fblog-cli`；运行镜像只保留二进制、`public/build/` 与生产配置，不含 Node/Rust 工具链。容器以 `CMD ["./fblog-cli", "start"]` 启动，因此一次性任务可以直接用 `./fblog-cli task ...` 覆盖命令。

`public/build` 使用命名卷：首次创建卷时会带入镜像中的 SPA 资源，迁移、预渲染、导出等一次性任务容器与正式服务共享同一份静态页。`storage/app/`、`contents/`、`config/production.yaml` 从宿主机 bind mount，保证 SQLite 与 Markdown 备份落在可持久化的目录。反向代理与 HTTPS 仍在宿主机终结。

## 后端分层

- `src/controllers/`：瘦处理器，只解析参数、调用模型或服务、渲染响应。
- `src/models/`：胖模型，查询、关联、状态变更与 DTO 转换都放在这里。
- `src/services/`：跨模型能力，包括 Markdown 渲染、Markdown 导入导出、发布同步与静态页预渲染。
- `src/cnblogs/`：MetaWeblog XML-RPC 客户端。
- `src/tasks/`：`cargo loco task` 命令，与后台按钮复用同一服务层。
- `src/dtos/`：线上 JSON 类型；Sea-ORM 实体不直接序列化响应。

所有配置通过 `AppContext.config` 读取，并由 `src/settings.rs` 反序列化为类型化结构；业务代码不调用 `std::env::var`。环境变量只在 `config/*.yaml` 的 `get_env` 插值中出现。

## 路由与认证

`src/app.rs` 把所有业务路由挂在 `/api` 前缀下，并注册 `publish`、`export`、`import`、`prerender`、`hash_password` 任务。Loco 默认路由仍保留用于健康检查。

管理端除登录外都带 `auth::JWT` extractor。登录流程：

1. `Settings::from_context` 读取 `ADMIN_PASSWORD_HASH`；
2. `loco_rs::hash::verify_password` 校验明文密码；
3. 用 `auth.jwt.secret` 签发 JWT；
4. 写入名为 `fblog_admin` 的 HttpOnly Cookie；当 `base_url` 以 `https://` 开头时同时设置 `Secure`。

Cookie 的 `SameSite` 为 `Lax`，路径为 `/`。未登录访问管理接口会在进入处理器前返回 401。

## 发布流程

`services::publish::publish_and_sync` 是 CLI 任务与后台按钮共用的入口：

1. 按 slug 查找文章；
2. 写入 `published_at`，标记为已发布；
3. 若启用博客园同步且不是 dry-run，调用 MetaWeblog，并把成功或失败结果写回 `posts` 表；
4. 若 `content.auto_export` 为 true，导出该篇 Markdown；
5. 调用预渲染，重建静态文章页、`sitemap.xml` 与 `rss.xml`。

阻塞的 XML-RPC 调用通过 `tokio::task::spawn_blocking` 隔离，避免阻塞异步运行时。

## SEO 预渲染

`src/services/prerender.rs` 从 SQLite 读取已发布文章，生成：

- `public/build/posts/<slug>/index.html`：包含 title、description、Open Graph、canonical 与静态正文；
- `public/build/sitemap.xml`；
- `public/build/rss.xml`。

静态页会从 `public/build/index.html` 提取带哈希的 script/link 标签，确保引用与最新前端构建一致。访问静态文章页时使用结尾斜杠（`/posts/<slug>/`）最稳妥。

## 资源约束

2GB 内存、2Mbps 带宽的设计约束体现在：

- 本地或 CI 构建镜像，服务器只运行一个 Loco 容器；
- 运行镜像不携带 Node、PostgreSQL、Redis 或常驻队列；
- Element Plus 按需引入，前端页面按路由分包；
- SQLite 连接池 `max_connections: 1`，足以承载个人博客的低并发写入。
