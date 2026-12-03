---
name: loco
description: 编写、审查或调试本仓库的 Loco 应用时使用。涉及 AppContext、控制器、Sea-ORM 模型与迁移、后台任务、CLI、配置、认证或测试，都先加载本技能，按 Loco 惯例实现，不要凭其他 Rust Web 框架的经验猜测 API。
---

# Loco 应用开发

Loco 是 **Rails for Rust**。不确定某个功能该怎么做时，答案几乎总是「按 Rails 的方式」；Loco 与 Rails 的差异都是 Rust 语言约束造成的。

## 三条最重要的规则

1. **先生成，再编辑。** 用 `cargo loco generate <thing>` 生成文件，它同时会写好 `mod` 声明与路由注册。Rust 没有自动加载，手写接线最容易造成「代码存在但 404」。
2. **用框架自带能力。** Loco 已提供 ORM、后台队列、定时任务、邮件、任务运行器、存储、缓存与测试脚手架。为此再引第三方 crate 是常见错误。
3. **胖模型、瘦控制器。** 查询与创建放在 `impl Model`，状态变更放在 `impl ActiveModel`；处理器只解析参数、调用模型方法、渲染响应。

## 一切围绕 `AppContext`

处理器通过 `State(ctx): State<AppContext>` 拿到上下文，常用字段：

| 字段 | 用途 |
|---|---|
| `ctx.db` | 所有 Sea-ORM 查询 |
| `ctx.config` | 类型化的 `config/<env>.yaml`，**唯一**配置来源 |
| `ctx.storage` / `ctx.cache` | 文件存储 / 缓存抽象 |
| `ctx.queue_provider` | 后台队列 |
| `ctx.shared_store` | 类型化依赖注入槽，在 `Hooks::after_context` 填充 |
| `ctx.environment` | 当前环境 |

## 目录分工

```
src/
  app.rs                  Hooks 实现：路由、任务、钩子、初始化器
  controllers/            瘦处理器 + routes()
  models/                 领域逻辑；_entities/ 由生成器维护，禁止手改
  services/               跨模型的服务（Markdown 渲染、md 导入导出等）
  dtos/                   线上 JSON 类型；实体不直接序列化
  views/                  响应类型
  tasks/                  `cargo loco task` 命令
  cnblogs/                博客园 MetaWeblog 同步
migration/src/            Sea-ORM 迁移
config/<env>.yaml         所有配置（含中间件）
tests/requests/           请求测试
```

## 按需查阅（渐进式披露）

先读下面三份之一，再按主题深入：

| 场景 | 文档 |
|---|---|
| 刚接手或新建应用 | `references/starter-app.md` |
| 修改现有应用 | `references/workflow.md`（生成 → 迁移 → 编辑 → 验证） |
| 编译报错 | `references/errors.md`（按症状查原因） |
| 写任何 Loco 代码前 | `references/doctrine.md` |
| 确认某个 `loco_rs` API 是否存在 | `references/api-index.md`（rustdoc 生成，不要凭记忆猜 API 名） |
| 任何数据库操作 | `references/sea-orm-index.md`（查询方法多在 trait 上） |
| 具体主题 | `references/recipes/` 下对应配方 |

## 常用命令

```sh
cargo loco start
cargo loco generate model posts title:string! body:text
cargo loco db migrate
cargo loco task publish --slug <slug>
cargo loco routes
cargo loco doctor
```

## 完成前必须做

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

并检查：没有实体被直接序列化进响应；没有 `tokio::spawn`；没有 `std::env::var`；处理器里没有 `.unwrap()`；没有手改 `src/models/_entities/`。
