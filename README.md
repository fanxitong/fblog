# fblog 个人博客

基于 [Loco](https://loco.rs)（Rails for Rust）的个人博客。Rust 后端提供 REST API 并托管前端静态资源；前端使用 Vue 3 + TypeScript + Element Plus + Tailwind CSS，源码在 `webui/`，由 Vite+（`vp`）与 pnpm 管理。文章正文存 SQLite，可导出为 `contents/<slug>.md`；发布时可同步到博客园。

设计文档使用 mdBook 编写，见 [`docs/`](docs/src/SUMMARY.md)。

## 快速开始

```sh
# 后端：生成管理员密码哈希，写入 ADMIN_PASSWORD_HASH 环境变量
cargo loco task hash_password password:<你的密码>

# 安装前端依赖（vp 会根据 packageManager 调用 pnpm）
vp install --frozen-lockfile

# 初始化数据库（开发环境自动迁移，生产环境需要显式执行）
vp run migrate

# 启动后端（http://localhost:5150）
vp run dev:server

# 另开终端：启动前端开发服务器（http://localhost:5173）
vp dev
```

## 构建与检查

所有构建与检查都收敛为单条命令，复杂步骤由 `builder/` 下的 Node 脚本顺序执行：

```sh
vp run check:all
vp run build:release
```

`build:release` 依次执行 `vp build` → `vp run prerender` → `vp run export` → `vp run build:rust`。`vp build` 会清空 `public/build`，所以必须先构建前端再生成静态页。

## Docker 部署

镜像在本地或 CI 构建，服务器只拉取镜像并运行 Compose：

```sh
vp run docker:build       # 构建 fblog:local
vp run docker:check       # 构建 fblog:ci 并校验 compose 配置
vp run deploy:ubuntu      # 拉取镜像、迁移、预渲染、导出并启动服务
```

运行镜像只保留 `fblog-cli`、`public/build/` 与 `config/production.yaml`。`public/build` 使用命名卷，一次性任务容器与正式服务共享预渲染结果；`storage/app/`、`contents/` 与 `config/production.yaml` 从宿主机 bind mount。密钥放在服务器 `/etc/fblog.env`，模板见 `.env.example`。

## 常用命令

| 命令 | 说明 |
|---|---|
| `vp run migrate` | 执行数据库迁移 |
| `vp run prerender` | 重新生成静态文章页、sitemap、rss |
| `vp run export [slug:<slug>]` | 把文章导出为 Markdown |
| `vp run import [overwrite_sync:true]` | 从 `contents/` 导入 Markdown |
| `vp run publish slug:<slug>` | 发布并同步到博客园（`dry_run:true` 为演练） |
| `vp run hash-password password:<密码>` | 生成管理员密码哈希 |
| `vp check` / `vp run types:check` | 前端格式、lint 与类型检查 |
| `vp run fmt:check` / `vp run clippy` / `vp run test:rust` | 后端检查与测试 |
| `vp run check:all` | 全量检查（后端、前端、文档） |
| `vp run build:release` | 完整生产构建 |
| `mdbook serve docs` | 预览设计文档 |

## 环境变量

开发环境可选，生产环境必填：

| 变量 | 说明 |
|---|---|
| `DATABASE_URL` | SQLite 连接串，如 `sqlite://storage/app/database.sqlite?mode=rwc` |
| `JWT_SECRET` | **base64 编码**的 JWT 密钥 |
| `ADMIN_PASSWORD_HASH` | `vp run hash-password` 生成的 Argon2 哈希 |
| `HOST` | 站点完整地址，如 `https://blog.example.com` |
| `CNBLOGS_ENDPOINT` | `https://rpc.cnblogs.com/metaweblog/<博客名>` |
| `CNBLOGS_USERNAME` / `CNBLOGS_TOKEN` | 博客园登录名与 MetaWeblog 专用令牌 |
| `CNBLOGS_SYNC_ENABLED` | 是否启用同步，默认 `false` |

> Docker Compose 的 `env_file` 会插值变量，Argon2 哈希中的 `$` 要写成 `$$`。

## 约定

- SQLite 是正文、标签与同步状态的**唯一事实源**；`contents/*.md` 是导出/备份产物。直接改 md 不会生效，需要运行 `vp run import`。
- 前端命令只写 `vp`；`pnpm` 由 `packageManager` 与 lockfile 固定，通过 `vp install` 调用。
- `package.json` 保留前后端必要薄脚本；复杂的多步骤编排放 `builder/`，Docker 相关脚本放 `builder/docker/`。
- 所有注释与文档使用中文；函数名、类型名与命令保持英文。
- 本项目只使用 CodeBuddy 作为智能体，配置在 `.codebuddy/`。

详细设计、API 列表与部署步骤见 [`docs/src/SUMMARY.md`](docs/src/SUMMARY.md)。
