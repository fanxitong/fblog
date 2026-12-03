# 简介

fblog 是一个部署在轻量云服务器上的个人博客。后端使用 [Loco](https://loco.rs) 1.4，前端使用 Vue 3 + TypeScript + Element Plus + Tailwind CSS v4。目标是单个 Rust 二进制同时提供 REST API 和静态资源，服务器无需常驻 Node、PostgreSQL 或 Redis。

## 已确定的取舍

- **REST API + Vue SPA**：不引入 Inertia。Loco 只负责 API、静态托管、数据库与后台任务；页面导航由前端路由负责。
- **前后端平铺在同一仓库**：后端源码在 `src/`，前端源码在 `webui/`，构建产物在 `public/build/`。
- **SQLite 是唯一事实源**：文章正文、标签、发布状态与博客园同步状态都存在 `storage/app/database.sqlite`。
- **`contents/` 是导出产物**：`contents/<slug>.md` 用于备份、版本控制和离线编辑；直接改 md 不会自动影响站点，必须运行导入任务。
- **单管理员**：没有 `users` 表；配置中的 Argon2 密码哈希用于登录校验，JWT 写入 HttpOnly Cookie。
- **同步到博客园**：通过 MetaWeblog XML-RPC 发布，默认关闭，避免本地误触发外部发布。

## 目录速览

```text
fblog/
├── src/                  # Loco 后端：控制器、模型、服务、任务、博客园客户端
├── migration/src/        # Sea-ORM 迁移，由生成器维护
├── webui/                # Vite 根；页面按 pages/<X>Page/ 组织
├── public/build/         # 前端构建产物 + 预渲染静态页（gitignore）
├── contents/             # 导出的 Markdown（纳入版本控制）
├── config/               # development / production / test 三套配置
├── docs/                 # 本 mdBook 的源码
├── storage/app/          # SQLite 数据库（gitignore）
└── .codebuddy/           # 项目智能体技能与规则
```

## 阅读顺序

第一次接手建议按 SUMMARY 顺序阅读：先跑通本地环境，再理解架构与数据模型，随后查看 API、内容流程和部署步骤。故障排查章节收集了常见错误与对应处理方式。
