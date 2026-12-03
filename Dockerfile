# syntax=docker/dockerfile:1

# 前端构建阶段：Vite+ 官方镜像按 packageManager 调用 pnpm。
FROM ghcr.io/voidzero-dev/vite-plus:1.8.0 AS web
WORKDIR /app

# 先复制依赖清单，让依赖安装层可以被缓存。
COPY --chown=vp:vp package.json pnpm-lock.yaml pnpm-workspace.yaml vite.config.ts tsconfig.json ./
COPY --chown=vp:vp webui/ ./webui/
RUN vp install --frozen-lockfile
RUN vp build

# 后端编译阶段：只复制编译所需源码，静态页来自上一阶段。
FROM rust:1-slim-bookworm AS builder
WORKDIR /app
RUN apt-get update \
    && apt-get install -y --no-install-recommends build-essential pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock ./
COPY migration ./migration
COPY src ./src
COPY --from=web /app/public/build ./public/build
RUN cargo build --release --bin fblog-cli

# 运行阶段：不保留 Node 与 Rust 工具链，只留下二进制、静态资源和生产配置。
FROM debian:bookworm-slim
WORKDIR /app
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates libssl3 libsqlite3-0 \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/fblog-cli ./fblog-cli
COPY --from=web /app/public/build ./public/build
COPY config/production.yaml ./config/production.yaml
RUN mkdir -p storage/app contents
EXPOSE 5150

# 用 CMD 而非 ENTRYPOINT，便于一次性任务容器直接覆盖命令。
CMD ["./fblog-cli", "start"]
