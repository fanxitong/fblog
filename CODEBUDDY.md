# fblog 个人博客

基于 [Loco](https://loco.rs) 的个人博客：Rust 后端提供 REST API 并托管前端静态资源，Vue 3 + TypeScript 前端源码放在 `webui/`。数据存 SQLite（`storage/app/database.sqlite`），`/contents/` 保存导出的 Markdown 文件，发布时可同步到博客园。部署目标是 2GB 内存、2Mbps 带宽的轻量 Ubuntu 服务器。本项目只使用 CodeBuddy 作为智能体，配置见 `.codebuddy/`。

设计文档用 mdBook 维护，源码在 `docs/`，预览 `mdbook serve docs`，构建 `vp run check:docs`。

## 项目结构

- `src/app.rs`、`src/lib.rs` — Loco 应用装配：路由、任务、钩子。
- `src/controllers/` — 按资源组织的瘦处理器。
- `src/models/` — Sea-ORM 模型与领域逻辑；`_entities/` 由生成器维护，禁止手改。
- `src/services/` — Markdown 渲染、md 导入导出等跨模型服务。
- `src/cnblogs/` — 博客园 MetaWeblog 同步（复用 fans 项目的实现）。
- `src/dtos/`、`src/views/` — 线上 JSON 类型，实体不直接序列化。
- `src/tasks/` — `cargo loco task` 命令：`publish`、`export`、`import`、`prerender`。
- `migration/src/` — Sea-ORM 迁移。
- `webui/` — 前端源码根；`webui/pages/<X>Page/` 每页至少含 `X.vue` 与 `index.ts`，复杂页面可拆出 `X.vue.ts`、`X.vue.css`。
- `public/build/` — 前端构建产物，由 Loco 静态中间件托管（已 gitignore）。
- `contents/` — 文章导出的 Markdown 文件（纳入版本控制，**不是**事实源）。
- `config/` — `development` / `production` / `test` 三套配置。
- `builder/` — 前后端编排脚本：`build-release.js`、`check-all.js` 与共享执行器 `lib/run-steps.js`。
- `builder/docker/` — Docker 相关脚本：`build.js`、`check.js`、`deploy.js`。
- `scripts/` — 仅放前端项目相关的构建脚本；本轮未新增，且不应被 `vp check` 忽略。
- `Dockerfile` / `compose.yaml` / `.env.example` — 三段镜像、Compose 部署与环境模板。
- `tests/` — 请求测试与模型测试。

## 常用命令

```sh
# 依赖与前端
vp install --frozen-lockfile
vp dev
vp check
vp build

# 前端与后端薄脚本
vp run dev:server
vp run migrate
vp run prerender
vp run export
vp run import
vp run publish slug:<slug> [dry_run:true]
vp run hash-password password:<密码>

# 检查与构建
vp run fmt:check
vp run clippy
vp run test:rust
vp run types:check
vp run check:docs
vp run check:all
vp run build:release

# Docker
vp run docker:build
vp run docker:check
vp run deploy:ubuntu
```

## 约定

- **中文优先**：文档、配置注释、代码注释全部中文。公共项用 `///`，关键步骤用 `//` 解释「为什么」，不要空泛复述代码。函数名、类型名、命令保持英文。
- **vp 统一入口**：前端命令只写 `vp`；`pnpm` 仍由 `packageManager` 与 `pnpm-lock.yaml` 固定，通过 `vp install --frozen-lockfile` 调用。package.json 脚本用 `vp run <script>` 执行，不要写 `pnpm run` / `pnpm exec`。
- **脚本分层**：`package.json` 只保留前后端必要单行脚本与指向 builder 的薄别名；复杂链式命令不内联，放 `builder/`。系统或 Docker 相关脚本放 `builder/docker/`；`scripts/` 只放前端构建脚本。
- **Loco 惯例**：先 `cargo loco generate` 再编辑；胖模型、瘦控制器；不在业务代码里读环境变量，设置统一放 `config/*.yaml` 的 `settings:` 并用 `get_env` 插值。
- **数据事实源**：正文与同步状态都在 SQLite；`/contents/*.md` 是导出/备份产物。直接改 md 不会生效，必须运行 `vp run import`。
- **前端**：Vite 根为 `webui/`，`@` 别名指向 `webui/`；Element Plus 通过 `unplugin-vue-components` / `unplugin-auto-import` 按需引入，Tailwind v4 负责布局与响应式；不要手写 Element Plus 组件的 import。
- **Docker**：运行镜像不含 Node/Rust 工具链；`public/build` 用命名卷，`storage/app`、`contents`、`config/production.yaml` 用 bind mount；密钥只经服务器 `/etc/fblog.env` 注入，不进镜像或仓库。
- **博客园**：`editPost` 是完全替换，必须以本地文章构造完整请求体；`categories` 必须含 `[Markdown]`，正文传原始 Markdown；同步令牌只经配置注入。

## 技能与规则

- `.codebuddy/skills/loco/` — 编写 Loco 代码时加载，含 API 索引与配方。
- `.codebuddy/rules/` — 代码风格、内容规范、博客园同步流程。

详细设计见 `@docs/src/SUMMARY.md`。
