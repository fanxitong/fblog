# 快速开始

## 环境要求

- Rust stable（与 `Cargo.toml` 中的 `rust-version` 兼容）
- Node.js 22+ 与 Vite+ CLI：`vp`（`vp install` 会根据 `packageManager` 调用 pnpm）
- Docker / Compose：仅容器部署时需要
- mdBook：仅在预览或构建本文档时需要

本项目不需要 PostgreSQL、Redis 或外部对象存储。

## 本地启动

```sh
# 1. 生成管理员密码哈希，把输出的 ADMIN_PASSWORD_HASH 写入环境变量
vp run hash-password password:你的明文密码

# 2. 安装前端依赖
vp install --frozen-lockfile

# 3. 初始化数据库；开发环境 auto_migrate 为 true，也可以显式迁移
vp run migrate

# 4. 启动后端：默认 http://localhost:5150
vp run dev:server
```

另开一个终端启动前端开发服务器：

```sh
vp dev
```

Vite 默认监听 `http://localhost:5173`，并把 `/api` 请求代理到 `http://localhost:5150`。开发期静态资源由 Vite 提供；生产环境由 Loco 的静态中间件托管 `public/build/`。

## 环境变量

开发环境大多有默认值；生产环境关键变量**没有默认值**，缺失时应直接启动失败。

| 变量 | 用途 | 生产环境 |
|---|---|---|
| `DATABASE_URL` | SQLite 连接串，如 `sqlite://storage/app/database.sqlite?mode=rwc` | 必填 |
| `JWT_SECRET` | base64 编码的 JWT 密钥 | 必填 |
| `ADMIN_PASSWORD_HASH` | `hash-password` 任务生成的 Argon2 哈希 | 必填 |
| `HOST` | 站点完整地址，如 `https://blog.example.com` | 必填 |
| `SITE_TITLE` / `SITE_DESCRIPTION` | 站点标题与描述 | 可选 |
| `CNBLOGS_ENDPOINT` | MetaWeblog 地址 | 启用同步时必填 |
| `CNBLOGS_BLOG_ID` | 博客园 blogId | 启用同步时必填 |
| `CNBLOGS_USERNAME` / `CNBLOGS_TOKEN` | 博客园登录名与专用令牌 | 启用同步时必填 |
| `CNBLOGS_SYNC_ENABLED` | 是否启用同步，默认 `false` | 可选 |
| `PORT` / `BINDING` / `LOG_LEVEL` | 服务端口、监听地址与日志等级 | 可选 |

> JWT_SECRET 必须是 base64，因为 Loco 会先解码再使用。

## 首次验证

```sh
# 公开接口
curl http://localhost:5150/api/site
curl http://localhost:5150/api/posts

# 管理接口：未登录应返回 401
curl -i http://localhost:5150/api/admin/posts

# 登录后再访问管理接口
curl -i -c cookies.txt -X POST http://localhost:5150/api/admin/login \
  -H 'Content-Type: application/json' -d '{"password":"你的明文密码"}'
curl -b cookies.txt http://localhost:5150/api/admin/posts
```

## 生产构建

`vp build` 会清空 `public/build/`，因此必须先构建前端，再生成静态页。完整流程已收敛为单条命令：

```sh
vp run build:release
```

它依次执行 `vp build`、`vp run prerender`、`vp run export`、`vp run build:rust`。

## Docker 部署

```sh
vp run docker:build
vp run docker:check
vp run deploy:ubuntu
```

镜像构建只做前端构建与 Rust 编译；迁移、预渲染和导出由 `builder/docker/deploy.js` 在挂载生产库后执行。详见[部署](deployment.md)。

## 常用检查

```sh
vp run check:all
```

它依次执行后端格式、Clippy、测试、前端检查、类型检查与文档构建。也可单独运行：

```sh
vp run fmt:check
vp run clippy
vp run test:rust
vp check
vp run types:check
vp run check:docs
```

CI 会在推送和 PR 时执行上述检查、Docker 镜像构建与文档构建。
