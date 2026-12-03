# Loco 准则

Loco 是 Rust 版 Rails。这不是口号，而是设计契约。不确定某件事在 Loco 里该怎么做时，答案几乎总是「按 Rails 的方式」。Loco 与 Rails 不同的地方，都是 Rust 强制造成的，绝不代表 Loco 反对 Rails。

写任何代码前先读本文，了解好的 Loco 代码是什么样。

## 从 Rails 原样继承的部分

**约定优于配置。** 文件布局、命名和接线都是固定的：`src/models/users.rs`、`src/controllers/auth.rs`、`src/mailers/auth.rs`、`migration/src/mYYYYMMDD_HHMMSS_name.rs`。不要自创布局，不要新增 `services/`、`repositories/` 或 `utils/` 目录——Rails 没有，Loco 也没有。如果觉得自己需要这些目录，说明代码应放在模型上。

**默认菜单已配好。** Loco 自带 ORM、队列、调度器、邮件器、任务运行器、存储、缓存和测试脚手架。它们已经为你选好并接线。为 Loco 已有能力再引入 crate，是智能体写 Loco 代码时最常见的错误。

**胖模型、瘦控制器。** 领域逻辑在模型上；控制器只解析输入、调用一两个模型方法并渲染响应。

**集成系统优于解耦纯洁性。** 没有仓库层、服务对象，也没有「领域」与「持久化」之间的 DTO 转换仪式。模型*就是*领域对象，并且知道如何持久化自己。这是刻意采用的 Active Record。

## Rust 强制产生的差异

必须内化下面这些点，因为在这些地方猜「Rails 会怎么做」会得到编译不过的代码，而猜「惯用 Rust 会怎么做」会得到与框架对抗的代码。

### 1. 没有 `method_missing` → 自己写查询方法

Rails 在运行时合成 `User.find_by_email(...)`。Rust 做不到，所以 Loco 的惯例是**在 `impl Model` 上显式写出来**。准则没变——模型上有一个具名查询方法——只是实现要手写。

```rust
impl Model {
    /// # 错误
    /// 用户不存在时返回 `ModelError::EntityNotFound`。
    pub async fn find_by_email(db: &DatabaseConnection, email: &str) -> ModelResult<Self> {
        users::Entity::find()
            .filter(model::query::condition().eq(users::Column::Email, email).build())
            .one(db)
            .await?
            .ok_or_else(|| ModelError::EntityNotFound)
    }
}
```

控制器里直接写裸 `Entity::find().filter(...)` 是胖控制器的坏味道，说明本该存在于模型上的查询方法缺失。

### 2. 所有权 → 状态变更消费 `self` 并返回持久化后的 `Model`

Rails 原地修改：`user.update!(verified_at: Time.now)`。Rust 的所有权模型让原地修改已持久化记录变得别扭，所以 Loco 的惯例是**在 `impl ActiveModel` 上写消费型变更，返回新的 `Model`**：

```rust
impl ActiveModel {
    pub async fn verified(mut self, db: &DatabaseConnection) -> ModelResult<Model> {
        self.email_verified_at = ActiveValue::Set(Some(Local::now().into()));
        Ok(self.update(db).await?)
    }
}
```

调用方式是 `user.into_active_model().verified(&ctx.db).await?`。准则与 Rails 相同——模型上的具名领域操作，而不是控制器里戳字段。所有权只是把它从原地变更变成了消费方法。

### 3. 没有自动加载 → 生成器不可选

Rails 自动加载 `app/models/*.rb`。Rust 要求在 `src/app.rs` 中显式写 `mod` 声明、路由注册和 worker 注册。这些接线是机械的、容易出细微错误，而且每一部分都有生成器。**因此 `cargo loco generate` 在 Loco 中比 `rails g` 在 Rails 中更重要，而不是更不重要。** 先生成，再编辑生成的文件。

永远不要手改 `src/models/_entities/`——它从数据库结构重新生成，你的修改会被清除。代码写在 `src/models/<name>.rs`，该文件从 `_entities` 重新导出类型。

### 4. 没有继承 → `ApplicationController` 变成中间件 + extractor

Rails 把横切行为放进基类：`before_action :authenticate`。Rust 没有类继承，Loco 把它拆成两种机制：

- **横切的、每请求的基础设施**（CORS、压缩、超时、日志、限流）是**中间件**，在 `config/*.yaml` 中配置。
- **每个处理器的要求**（用户是否登录）是处理器签名中的 **extractor**：`auth: auth::JWT`。类型系统会强制它——接受 `auth::JWT` 的处理器不可能在未认证时运行。

中间件顺序是 **LIFO**：最后添加的中间件最先接触外部请求。这与直觉读法相反，是最常见的中间件错误。

### 5. 异常 → `Result`

Rails 抛异常，rescue 处理器转成 500。Loco 返回 `loco_rs::Result<T>`，用 `?` 传播。后果：

- 处理器返回 `Result<Response>`。用 `?`，绝不在处理器或 worker 中用 `.unwrap()` / `.expect()`——那里的 panic 是请求崩溃，不是 500。
- `ModelError` 会自动转成 `Error`，所以处理器里调用模型只需 `.await?`。
- 返回框架的类型化错误（`Error::NotFound`、`Error::Unauthorized`、`unauthorized(...)`、`bad_request(...)`）才能得到正确状态码。`Error::string("not found")` 这种字符串错误会返回 500，是错的。
- 要带着自己的消息向上传播外部错误（或 `None`），用 prelude 中的 `.or_err("...")`，而不是 `.map_err(|e| Error::string(..))`。它会保留原始错误作为 `source()`。它不叫 `context`，因此不与 `anyhow::Context` 冲突。

### 6. 混入 → trait

Rails 用 `include Concern`，Loco 用 trait，重要的是这些：

| Trait | Rails 对应物 | 用途 |
|---|---|---|
| `Validatable` | `validates :email, ...` | `ActiveModel` 上的声明式校验 |
| `ActiveModelBehavior` | `before_save` 回调 | 生命周期钩子；在这里调用 `self.validate()?` |
| `Authenticable` | Devise 的用户契约 | 让认证中间件找到你的用户 |
| `Hooks` | `config/application.rb` | 应用级接线：路由、worker、任务、种子数据 |

### 7. Ruby 的运行时配置 → 类型化声明式 YAML

Rails 的 initializer 是任意 Ruby 代码。Loco 配置是 `config/<env>.yaml`，反序列化成类型化结构体，通过 `ctx.config` 访问。因为它是声明式且类型化的，规则比 Rails 更严格：**应用代码不读 `std::env::var`。** 可配置的值属于 `config/*.yaml`。密钥通过配置中的环境变量插值进入，而不是散落在处理器里的临时环境读取。

## Task、Worker 与 Scheduler

Rails 对这三者的划分很清楚，Loco 完全照搬。搞错它们是生成代码中最常见的结构性错误。

| Loco | Rails 对应物 | 触发方式 | 运行位置 | 使用场景 |
|---|---|---|---|---|
| **`Task`** | `rake task` | 人在命令行调用：`cargo loco task <name>` | 独立进程，执行一次后退出 | 一次性或运维工作：回填、报表、导入、后台数据修复 |
| **`BackgroundWorker`** | Active Job | 代码在请求中调用：`perform_later` | 队列 worker 进程 | 请求必须先返回，工作随后完成：邮件、缩略图、webhook |
| **Scheduler** | `whenever` / cron | 时钟，依据 `config/<env>.yaml` 的 `scheduler:` 配置 | **启动子进程**调用任务或命令 | 需要按挂钟时间定期执行 |

关键结构事实：**调度器不包含工作。** 它的 `Job` 结构体里的 `run: String` 是「任务名加任务参数」，并以子进程执行。因此 Loco 中的周期性工作永远是*两部分*：执行工作的 `Task`，以及按 cron 表达式运行该任务的调度项。就像 `whenever` 生成调用 `rake` 的 crontab。

判断流程：

- 用户的 HTTP 请求需要在这件事完成前返回吗？→ **Worker**。
- 需要每天凌晨 3 点执行吗？→ **Task**，再加指向它的**调度项**。
- 需要人手动执行一次或偶尔执行吗？→ **Task**。
- 是「每天凌晨 3 点，而且很慢」吗？→ 仍是按计划运行的 **Task**。调度器在独立进程运行它，不需要做成 worker。

`tokio::spawn` 永远不是答案。它不持久、不重试、不可观测，并随进程退出而消失。想用它时，实际需要的是 `BackgroundWorker`。

## 原则的操作化

完成前对照下面各条检查自己的输出。

### P1 — 用自带能力

Loco 已经提供基础设施。在 Loco 已有能力时引入外部 crate 或手写基础设施，是智能体写 Loco 代码时最常见的失败模式。

| 需要 | 使用 | 不要 |
|---|---|---|
| 发邮件 | `src/mailers/` 中的邮件器，`AuthMailer::send_welcome(&ctx, &user)` | `lettre`、手写 SMTP 客户端 |
| 密码哈希 | `loco_rs::hash::hash_password` / `verify_password` | 直接用 `argon2`、`bcrypt`、`rand` |
| 在请求之外执行工作 | `BackgroundWorker` + `perform_later` | `tokio::spawn` |
| 失败任务重试 | 队列的重试配置 | 手写 `tokio::time::sleep` 循环 |
| 存文件 | `ctx.storage` | `std::fs`、S3 SDK |
| 缓存值 | `ctx.cache` | `OnceLock` 里的 `HashMap` |
| 唯一公开 ID | 生成的 `pid`（`Uuid`） | 自己的 ID 方案 |
| 分页 | `model::query::PaginationQuery` | 手写 `LIMIT`/`OFFSET` 运算 |
| 校验 | `Validatable` | 处理器里写 `if` 判断 |
| 读配置 | `ctx.config` | `std::env::var` |

重新造轮子不一定体现在 `Cargo.toml` 里。手写的重试/退避循环没有新增依赖，但仍是 P1 违规。

### P2 — 胖模型、瘦控制器

查询与创建放在 `impl Model`。状态变更放在 `impl ActiveModel`，消费 `self` 并返回持久化后的 `Model`。处理器只负责编排：

```rust
#[debug_handler]
async fn register(
    State(ctx): State<AppContext>,
    Json(params): Json<RegisterParams>,
) -> Result<Response> {
    let user = users::Model::create_with_password(&ctx.db, &params).await?;
    AuthMailer::send_welcome(&ctx, &user).await?;
    OnboardingWorker::perform_later(&ctx, OnboardingWorkerArgs { user_id: user.id }).await?;
    let user = user.into_active_model().set_onboarding_started(&ctx.db).await?;
    format::json(UserResponse::from(&user))
}
```

如果 `src/models/<name>.rs` 只有 `impl ActiveModelBehavior for ActiveModel {}`，而控制器有 80 行，设计就倒置了。

### P3 — 校验与不变量在模型上

字段规则用 `Validatable`。用 `ActiveModelBehavior::before_save` 执行它们（`self.validate()?`）并填充派生字段（`pid`、`api_key`）。不要在处理器里重复模型已经强制的规则。

### P4 — 用配置，不用环境变量

`config/<env>.yaml` → `ctx.config`。应用代码中不出现 `std::env::var`。

### P5 — 尊重框架契约

- 多语句不变量需要事务：`db.begin()` … `txn.commit()`。没有事务的先查后插是竞态，不是校验。
- 永远不要把实体直接序列化给客户端。`format::json(user)` 会泄露密码哈希和 API key。要渲染 `src/dtos/` 或 `src/views/` 中的 DTO。
- 使用 `loco_rs::prelude::*`。如果在控制器里直接 import `axum::` 类型，多半是在重新推导 prelude 已提供的东西。

### P6 — 先生成，再编辑

`cargo loco generate model|scaffold|controller|worker|mailer|task|migration`。生成器同时写文件和接线。手写接线是「代码存在但永远不会被访问」这类 bug 的来源。

## 坏味道（按严重程度排序）

出现以下任何一项，代码都不够 Loco：

1. 实体直接序列化到响应（泄露凭据）。
2. 用 `tokio::spawn` 做后台工作。
3. 为 P1 表中已有的能力新增依赖。
4. 处理器里有业务逻辑或裸查询，而模型文件是空的。
5. 应用代码里出现 `std::env::var`。
6. 手写的重试/退避循环。
7. 没有事务的先查后插。
8. 处理器里的内联 `if` 校验重复了 `Validatable` 规则。
9. 修改了 `src/models/_entities/`。
10. 处理器或 worker 里出现 `.unwrap()` / `.expect()`。
