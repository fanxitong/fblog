# 部署

部署目标是一台 2GB 内存、2Mbps 带宽的 Ubuntu 24.04 服务器。服务器只需 Docker 与 Compose，不需要 Node.js、Rust、PostgreSQL 或 Redis。

## 构建镜像

镜像在本地或 CI 构建，使用三段式 Dockerfile：

1. Vite+ 官方镜像执行 `vp install --frozen-lockfile` 与 `vp build`，产出 `public/build/`；
2. Rust 镜像编译 `fblog-cli`；
3. 运行镜像只保留二进制、静态资源与生产配置，以 `CMD ["./fblog-cli", "start"]` 启动。

```sh
vp run docker:build       # 构建 fblog:local
vp run docker:check       # 构建 fblog:ci 并校验 compose 配置
```

镜像构建阶段不执行迁移、预渲染或导出，因为这些操作必须操作持久化后的生产数据库。

## 服务器准备

在部署目录放置 `compose.yaml`、`config/production.yaml`，并创建 `storage/app/` 与 `contents/`。密钥写在仅 root 可读的 `/etc/fblog.env`，模板见 `.env.example`：

```text
LOCO_ENV=production
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
JWT_SECRET=<base64 编码的随机密钥>
# Argon2 哈希含 $，Compose env_file 中需把每个 $ 写成 $$。
ADMIN_PASSWORD_HASH=$$argon2id$$...
HOST=https://blog.example.com
CNBLOGS_SYNC_ENABLED=false
```

`compose.yaml` 默认读取 `/etc/fblog.env`；本地校验时可通过 `FBLOG_ENV_FILE` 指向模板文件。生产配置没有 `JWT_SECRET`、`ADMIN_PASSWORD_HASH`、`DATABASE_URL` 和 `HOST` 的默认值，缺任一项都会在启动时失败。

## 部署脚本

```sh
vp run deploy:ubuntu
```

该入口对应 `builder/docker/deploy.js`，依次执行：

1. `docker compose pull`；
2. 一次性容器执行 `./fblog-cli db migrate`；
3. 一次性容器执行 `./fblog-cli task prerender`；
4. 一次性容器执行 `./fblog-cli task export`；
5. `docker compose up -d`；
6. `docker compose ps`。

支持 `--skip-pull` 与 `--skip-export`。迁移、预渲染、导出与正式服务共享命名卷和 bind mount，因此静态页与 Markdown 备份会写入正确位置。

## 数据卷与备份

- `public-build:/app/public/build`：命名卷，保存 SPA 资源与预渲染结果；
- `./storage/app:/app/storage/app`：SQLite 数据目录；
- `./contents:/app/contents`：导出的 Markdown 备份；
- `./config/production.yaml:/app/config/production.yaml:ro`：只读生产配置。

建议定期备份 `storage/app/database.sqlite`、`contents/`、`config/production.yaml` 与 `/etc/fblog.env`。SQLite 使用 WAL 模式，备份时同时保留 `-wal` 和 `-shm` 文件，或先执行 `vp run export` 再备份 Markdown。

## 反向代理与 HTTPS

Loco 容器映射到本地 `127.0.0.1:5150`。用 Caddy 或 nginx 终结 TLS 并转发到本地端口。Caddy 示例：

```text
blog.example.com {
    reverse_proxy 127.0.0.1:5150
}
```

必须配置 `HOST=https://blog.example.com`，这样：

- 登录 Cookie 会带 `Secure`；
- sitemap、RSS 与 canonical 使用正确域名；
- 站点信息接口返回正确的 `base_url`。

## 非 Docker 回退

若服务器无法运行 Docker，可在本机构建二进制与静态资源后上传：

```sh
vp run check:all
vp run build:release
```

上传 `target/release/fblog-cli`、`config/production.yaml`、`public/build/`、`contents/` 与 `storage/app/`，再用 systemd 启动 `fblog-cli start`。`public/build` 被清空后必须重新执行 `vp run prerender`。

## 发布流程

```sh
# 本地
vp run build:release

# 服务器
vp run deploy:ubuntu
```

内容更新后，若需要重建静态页，可执行 `vp run prerender`，或在后台点击重新生成静态页。
