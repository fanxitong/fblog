# 前端开发

## 工具链

前端源码在 `webui/`，Vite 根目录也是 `webui/`。仓库根目录的 `package.json` 提供前端与后端必要薄脚本，对外统一通过 `vp` 调用：

| 命令 | 作用 |
|---|---|
| `vp install --frozen-lockfile` | 安装依赖，按 `packageManager` 调用 pnpm |
| `vp dev` | 启动开发服务器（默认 5173） |
| `vp build` | 构建到 `public/build/` |
| `vp check` | 格式、lint 与类型检查 |
| `vp run types:check` | 单独执行 `vue-tsc --noEmit` |

`vp` 是 Vite+ 的统一命令入口；`packageManager: pnpm@12.25.1` 与 `pnpm-lock.yaml` 仍然是依赖版本的事实源，无需在命令中直接写 `pnpm exec`。`package.json` 中的其他脚本用 `vp run <script>` 执行。

`vite.config.ts` 的关键设置：

- `root: 'webui'`；
- `build.outDir: '../public/build'`，`emptyOutDir: true`；
- `@` 别名指向 `webui/`，因此入口处使用 `@/src/App.vue`、`@/pages/...`；
- 开发期 `/api` 代理到 `http://localhost:5150`；
- `lint.ignorePatterns` 与 `fmt.ignorePatterns` 排除 `builder/**`，但不排除 `scripts/**`。

## 页面组织

路由定义在 `webui/src/app.ts`：

| 路径 | 页面目录 | 职责 |
|---|---|---|
| `/` | `WelcomePage` | 首页文章列表 |
| `/posts/:slug` | `PostShowPage` | 文章详情、目录与原始 Markdown |
| `/tags` | `TagsPage` | 标签云 |
| `/archive` | `ArchivePage` | 年月归档 |
| `/about` | `AboutPage` | 关于页 |
| `/admin/login` | `LoginPage` | 管理员登录 |
| `/admin/posts` | `AdminPostListPage` | 文章管理 |
| `/admin/editor/:slug?` | `PostEditorPage` | 新建或编辑文章 |

每个页面目录至少包含 `X.vue` 与 `index.ts`；复杂页面可以拆出 `X.vue.ts` 或 `X.vue.css`。页面文件顶部用中文注释说明职责。

所有页面按需加载，管理端与文章详情不会进入首屏包，适合 2Mbps 带宽。

## 组件与样式

- Element Plus 通过 `unplugin-vue-components` 与 `unplugin-auto-import` 按 `ElementPlusResolver()` 自动引入；不要手写组件 import。
- 自动生成的类型声明位于 `webui/src/types/auto-imports.d.ts` 与 `components.d.ts`，由构建过程更新。
- Tailwind CSS v4 由 `@tailwindcss/vite` 接入，入口为 `webui/css/app.css`；负责布局与响应式，Element Plus 负责交互组件。
- 如果使用新的 Element Plus API 导致类型检查失败，先运行一次 `vp build` 重新生成声明，再运行 `vp run types:check`。

## API 封装

`webui/src/api/index.ts` 统一拼接 `/api` 前缀，携带 `credentials: 'include'`，并对非 2xx 响应抛出中文错误。页面只调用类型化方法，不直接写 URL 或处理 Cookie。

对应类型在 `webui/src/types/index.ts`，与后端 `src/dtos/` 保持一致。新增字段时要同时更新两侧定义。

## 构建产物

`vp build` 会清空 `public/build/`，生成带哈希的静态资源与 `index.html`。之后必须运行 `vp run prerender`，否则文章静态页和 sitemap 会丢失。开发期无需预渲染；Docker 部署时这两步分别发生在镜像构建阶段和 `builder/docker/deploy.js` 的一次性任务容器中。
