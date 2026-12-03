# 故障排查

## 启动与数据库

| 现象 | 原因 | 处理 |
|---|---|---|
| `unable to open database file` | `storage/app/` 目录不存在 | 创建目录：`mkdir -p storage/app`，或检查 Compose bind mount |
| `SQLite support disabled` | `loco-rs` 未启用 `db-sqlite` feature | 检查 `Cargo.toml` 的 features |
| YAML `mapping values are not allowed` | `sqlite::memory:` 未加引号 | 写成 `uri: 'sqlite::memory:'` |
| 生产环境误用开发密钥 | 关键变量缺失时有默认值 | 确认 `config/production.yaml` 未设置 default |
| 表结构变更后查询报错 | 实体与迁移不一致 | 依次运行 `vp run migrate`、`db reset`、`cargo loco-tool db entities` |

## 认证与接口

| 现象 | 原因 | 处理 |
|---|---|---|
| 管理接口一直返回 401 | `ADMIN_PASSWORD_HASH` 为空 | 用 `vp run hash-password password:<明文>` 生成并注入 |
| 登录成功但后续请求仍 401 | 请求未携带 Cookie | 前端确认 `credentials: 'include'`；curl 使用 `-c`/`-b cookies.txt` |
| 启动后 JWT 相关解码错误 | `JWT_SECRET` 不是 base64 | 重新生成 base64 密钥 |
| 文章详情 404 | 文章是草稿或 slug 不存在 | 发布文章，或用管理接口查看全部文章 |

可用 `docker compose run --rm fblog ./fblog-cli routes` 核对容器内已注册路由；所有业务路由都带 `/api` 前缀。

## 前端

| 现象 | 原因 | 处理 |
|---|---|---|
| 构建报 `@/App.vue`、`@/api` 无法解析 | `@` 别名指向 `webui/` 而路径多写了 `src` | 使用 `@/src/App.vue`、`@/src/api` |
| `vp check` 扫描了构建产物 | 忽略规则缺失 | 检查 `vite.config.ts` 的 `lint.ignorePatterns` 与 `fmt.ignorePatterns` |
| `Cannot find name 'ElMessage'` | 自动引入声明未生成 | 运行 `vp build` 后重新执行 `vp run types:check` |
| 页面样式被 Element Plus 覆盖 | Tailwind 与组件库层级冲突 | 在 `webui/css/app.css` 中调整 `@layer` 顺序 |

## 静态页与 SEO

| 现象 | 原因 | 处理 |
|---|---|---|
| 静态文章页 404 | `vp build` 清空了预渲染结果 | 重新运行 `vp run prerender` |
| 静态页引用不存在的 JS/CSS | 预渲染早于前端构建 | 严格按 `vp build` → `vp run prerender` 顺序执行，或使用 `vp run build:release` |
| 爬虫看不到正文 | 访问了 SPA 路由而非静态目录 | 使用 `/posts/<slug>/` 结尾斜杠形式 |
| sitemap 域名错误 | `HOST` 或 `base_url` 配置错误 | 设置正确的 `HOST=https://...` 并重新预渲染 |

## 内容任务

| 现象 | 原因 | 处理 |
|---|---|---|
| 改了 md 但站点没变化 | `contents/` 不是事实源 | 运行 `vp run import` |
| 导入后同步字段被覆盖 | 显式传了 `overwrite_sync:true` | 重新导出后再正常导入 |
| 导出产生大量 Git diff | 文件内容实际变化，或换行不一致 | 检查编辑器换行设置；导出已做内容哈希跳过 |
| 任务提示缺少参数 | Loco 任务参数使用 `key:value` | 写成 `slug:hello-loco`，不是 `--slug hello-loco` |

## 博客园同步

| 现象 | 原因 | 处理 |
|---|---|---|
| 提示「博客园同步未启用」 | `CNBLOGS_SYNC_ENABLED=false` | 确认后显式启用 |
| 提示凭据未配置完整 | endpoint / username / token 缺失 | 检查生产配置与环境变量 |
| 发布后 Markdown 格式丢失 | 用了 `getPost` 返回的 HTML 作为基底 | 始终以本地文章构造完整请求体 |
| 博客园正文显示成纯 HTML 文本 | `categories` 缺少 `[Markdown]` | 检查同步客户端的 `categories` 字段 |
| 重复同步创建了新文章 | `cnblogs_post_id` 未回写或被覆盖 | 检查数据库字段；导入时不要覆盖同步状态 |

先用 `vp run publish slug:<slug> dry_run:true` 验证本地发布流程，再启用真实同步。真实错误会写入 `posts.cnblogs_sync_error`，可在后台文章列表查看。

## Docker 部署

| 现象 | 原因 | 处理 |
|---|---|---|
| 容器启动即报缺少环境变量 | `/etc/fblog.env` 缺失或字段为空 | 对照 `.env.example` 补全，确认 `LOCO_ENV=production` |
| 管理员哈希被 Compose 当成变量 | `env_file` 会插值 `$` | 把 `ADMIN_PASSWORD_HASH` 中每个 `$` 写成 `$$` |
| 静态页面为空或回到 SPA | `public/build` 卷未写入预渲染结果 | 运行 `vp run deploy:ubuntu`，确认一次性任务容器使用同一命名卷 |
| 数据库改动在服务容器中不可见 | `storage/app` 未 bind mount | 检查 `compose.yaml` 的 `./storage/app:/app/storage/app` |
| `node\r: not found` | Windows 写出的脚本含 CRLF | 检查 `.gitattributes` 的 LF 规则，重新检出脚本 |
| 镜像过大 | 运行阶段误带 Node/Rust 工具链 | 确认 Dockerfile 使用三段构建，运行阶段只复制二进制与静态资源 |
| 健康检查失败 | 端口被占用或反向代理配置错误 | 检查 `127.0.0.1:5150` 映射与 Caddy/nginx 配置 |

## 日志

开发环境日志为 compact 格式，生产环境为 JSON。服务异常时先看：

```sh
docker compose logs -f fblog
cargo loco doctor
```

若错误发生在 Rust 编译阶段，再依次运行 `vp run fmt:check`、`vp run clippy`、`vp run test:rust` 定位。
