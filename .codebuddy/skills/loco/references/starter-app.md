# 你正在使用的应用

`loco new` 生成的不是空项目，而是一个可运行的应用：包含认证、用户模型、邮件器、示例任务和后台 worker，并且自带通过的测试。**你接下来被要求实现的大多数能力，项目里已经有可运行示例。**

在手工探索项目结构前先读本文。它比逐个目录翻找更准确，也更省时间。

## 新建应用

共有五个模板。选择模板基本会同时确定一到三个后续问题：

| 模板 | 数据库 | 后台任务 | 前端资源 |
|---|---|---|---|
| 服务端渲染 SaaS | 询问 | 询问 | **serverside**（固定） |
| 客户端渲染 SaaS | 询问 | 询问 | **clientside**（固定） |
| 带数据库与用户认证的 REST API | 询问 | 询问 | **none**（固定） |
| 轻量服务 | **none**（固定） | **async**（固定） | **none**（固定） |
| 高级 | 询问 | 询问 | 询问 |

三个问题的 CLI 参数如下：

| 参数 | 取值 | 含义 |
|---|---|---|
| `--db` | `sqlite`（默认）、`postgres`、`none` | SQLite 是单文件，零配置；Postgres 需要可连接的实例 |
| `--bg` | `async`（默认）、`queue-redis`、`queue-postgres`、`queue-sqlite`、`blocking` | `async` 在进程内执行任务，无需独立 worker；`queue-*` 需要对应后端和 `cargo loco start --worker`；`blocking` 会阻塞请求直到任务完成，仅用于测试 |
| `--assets` | `serverside`（默认）、`clientside`、`none` | `serverside` 使用 `assets/` 下的 Tera 模板；`clientside` 生成 `frontend/` 下的 React SPA；`none` 为纯 JSON API |

**同时提供三个参数即可跳过所有交互。** 再加上 `--name` 就是完全非交互方式，应始终这样调用：

```sh
loco new --name blog --db sqlite --bg async --assets none
```

`--embedded-assets` 会把静态文件嵌入二进制，仅对服务端渲染有效；对客户端渲染和纯 API 会被静默忽略。

### 运行前应问用户的三个问题

只需要三个事实，且都有合理默认值。按此顺序提问，答案确定后立即停止：

1. **应用类型**：JSON API、服务端渲染页面，还是 React 前端？这决定模板与 `--assets`。
2. **数据库**：除非用户另有要求，或提到部署到托管 Postgres，默认 SQLite。只有明确不需要持久化时才用 `none`。
3. **后台任务**：默认 `async`；只有任务需要跨重启存活或分布到多台机器时才用 `queue-*` 后端。

不要问其他问题。认证、邮件器和测试脚手架不是可选项，有数据库就会自带。

## 生成后的目录

带数据库时（`--db sqlite|postgres`，最常见）：

```text
src/
  app.rs                    Hooks 实现：路由、worker、任务、初始化器都在这里注册
  controllers/auth.rs       注册、登录、验证、忘记密码、重置、魔法链接，全部可用
  views/auth.rs             这些处理器渲染的 DTO
  models/
    _entities/users.rs     由数据库结构生成，禁止手改
    users.rs               用户模型：查询、密码处理、校验
  mailers/auth.rs           欢迎、忘记密码、魔法链接，含 html/text/subject 模板
  tasks/user_create.rs      一个可用 Task
  tasks/user_delete.rs      第二个可用 Task
  workers/downloader.rs     一个可用 BackgroundWorker
  dtos/common.rs            Page<T> 与 ApiError；scaffold 会额外生成 dtos/<复数>.rs
  fixtures/users.yaml       种子数据
migration/src/
  m20220101_000001_users.rs users 表
tests/
  requests/auth.rs          认证接口请求测试
  models/users.rs           模型测试，含 insta 快照
config/{development,test,production}.yaml
```

条件性内容：

| 条件 | 额外得到 |
|---|---|
| `--assets serverside` | `assets/`（Tera 视图、国际化、静态文件）与 `src/initializers/view_engine.rs` |
| `--assets clientside` | `frontend/`：Vite + React + react-router SPA，带类型化 API 客户端、登录页和认证守卫 |
| `--db none` | **没有**模型、迁移、邮件器、fixtures 或认证；用 `src/controllers/home.rs` + `src/views/home.rs` 替代认证控制器 |

认证和邮件器与数据库绑定：有数据库的应用两者都有，`--db none` 两者都没有，没有单独开关。

**`cargo loco start` 立即可用，`cargo test` 也立即通过。** 如果新生成的应用失败，问题在环境，不在代码。

## 起始应用是最好的参考

读配方前，先读磁盘上已经存在的可运行示例。它能编译，天然符合惯例，而且比长篇说明更短。

| 要写的内容 | 先读 |
|---|---|
| 带查询和校验的模型 | `src/models/users.rs` |
| 迁移 | `migration/src/m20220101_000001_users.rs` |
| 带路由和参数的控制器 | `src/controllers/auth.rs` |
| 响应 DTO | `src/views/auth.rs` |
| `Task` | `src/tasks/user_create.rs` |
| `BackgroundWorker` | `src/workers/downloader.rs` |
| 邮件器及模板 | `src/mailers/auth.rs` + `src/mailers/auth/welcome/` |
| 请求测试 | `tests/requests/auth.rs` |
| 需要登录用户的请求测试 | `tests/requests/prepare_data.rs`：`init_user_login` 与 `auth_header` 已写好，不要另造 |
| 带 fixtures 的模型测试 | `tests/models/users.rs` |
| 注册任何组件 | `src/app.rs` |

`src/app.rs` 是最该先读的文件。应用内每条路由、worker、任务与初始化器都在这里注册，它展示了注册代码应有的确切形态。

## 用户模型已提供的能力

不要重复实现以下内容：

- 密码哈希与校验；
- 每个用户自动生成的 `pid`（UUID）；
- `api_key`；
- 邮箱验证令牌与时间戳；
- 带过期时间的密码重置令牌；
- 魔法链接令牌；
- 在 `before_save` 中执行的 `Validatable` 规则。

涉及用户的需求应扩展 `src/models/users.rs`，而不是新建平行模型。

## `loco new` 之后的第一步

```sh
cd <app>
cargo loco doctor          # 写任何代码前先确认数据库可连接、配置正确
cargo loco routes          # 查看已经提供哪些路由
cargo test                 # 基线应为绿色，并保持绿色
```

每次运行生成器后再跑一次 `cargo loco routes`。这是证明生成内容确实可访问的最低成本方式：不出现在列表中的路由，无论文件里写了什么，都没有接线。
