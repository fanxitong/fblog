# 从需求到运行代码

`doctrine.md` 说明好的 Loco 代码长什么样；本文说明怎样在不浪费轮次的情况下写出来。

## 所有改动都遵循同一形状

```text
生成  →  迁移  →  编辑生成的文件  →  验证已接线  →  测试
```

跳过第一步是代价最高的错误。Rust 没有自动加载：手写的文件不是模块，手写的处理器不是路由，手写的 worker 永远不会被注册。代码能编译却永远不会被访问，症状是「接口 404」，会把排查方向带偏很久。

生成器同时写入**文件本身和所有必要接线**。以 `cargo loco generate worker mailer_retry` 为例：

| 生成内容 | 位置 |
|---|---|
| worker | `src/workers/mailer_retry.rs` |
| 模块声明 | 追加到 `src/workers/mod.rs` 的 `pub mod mailer_retry;` |
| 注册代码 | 注入 `src/app.rs` 的 `fn connect_workers` 之后 |
| 测试 | `tests/workers/mailer_retry.rs` |
| 测试模块声明 | 追加到 `tests/workers/mod.rs` |

这五处都需要知道；每个生成器都会做同样的事。

## 拆解需求

在动 CLI 前先读出需求里的组成部分。多数需求是下列组合，每一项恰好对应一个生成器：

| 用户说法 | 需要 | 生成器 |
|---|---|---|
| 「文章有标题和正文」 | 模型 + 迁移 | `generate model` |
| 「并且要常规 CRUD 接口」 | 模型 + 迁移 + DTO + 控制器（有 `frontend/` 时还有 React 页面） | `generate scaffold` |
| 「加一个做 X 的接口」 | 控制器 | `generate controller` |
| 「给 posts 加一列」 | 迁移 | `generate migration` |
| 「X 发生时发邮件」 | 邮件器 | `generate mailer` |
| 「并且请求不要等它」 | 后台 worker | `generate worker` |
| 「每天凌晨 3 点做 X」 | **任务** + 调度项 | `generate task`，然后 `generate scheduler` |
| 「需要手动回填 / 导入 / 执行」 | 任务 | `generate task` |
| 「只有登录用户能做」 | 无需新文件，处理器里加 extractor | 见 `recipes/auth.md` |
| 「缓存这个值避免重复计算」 | 无需新文件，用 `ctx.cache` | 见 `doctrine.md` 的 P1 |
| 「让它可配置」 | 无需新文件，用 `config/*.yaml` → `ctx.config` | 绝不用 `std::env::var` |

后三项与前七项同等重要：正确答案往往是**不新建文件**，因为 Loco 已具备该能力。新增任何东西前先查 `doctrine.md` 的 P1 表。

**周期性工作永远由两部分组成。** 调度器本身不承载逻辑，它的条目按名称调用任务。因此「每天凌晨 3 点」意味着一个真正执行逻辑的 `Task`，加上 `config/<env>.yaml` 中 `scheduler:` 下的一条配置。不能在调度项里直接写逻辑。

## 生成器清单

```sh
cargo loco generate model <name> <field:type>...
cargo loco generate scaffold <name> <field:type>... [--no-auth] [--without-tz]
cargo loco generate migration <Name> [field:type]...
cargo loco generate controller <name> [actions]... [--auth]
cargo loco generate task <name>
cargo loco generate worker <name>
cargo loco generate mailer <name>
cargo loco generate scheduler
cargo loco generate data <name>
cargo loco generate deployment docker|nginx|lambda
```

模型名必须是**复数**（`posts`、`comments`），生成器会像 Rails 一样从复数表名推导单数结构体名。

`scaffold` = `model` + 迁移 + 类型化 DTO（`src/dtos/`）+ CRUD 控制器。用户要 CRUD 时用它；接口不符合 CRUD 形态时分别用 `model` + `controller`。

没有 kind 参数：1.0 的生成器是自适应的。应用有 `frontend/` 时 `scaffold` 会同时生成 React 页面，否则只生成后端；`controller` 总是生成 JSON 控制器和请求测试。`--html`、`--htmx` 会被拒绝（现在没有生成器输出 Tera 视图），`--api` 是静默空操作，不要写。scaffold 生成的处理器默认要求 JWT，除非传 `--no-auth`；生成的控制器默认公开，除非传 `--auth`。

### 字段 DSL

反复写 `name:spec`。规则如下：

| 写法 | 含义 |
|---|---|
| `title:string` | 可空；裸类型默认可空 |
| `title:string!` | `NOT NULL` |
| `email:string^` | 唯一**且** `NOT NULL` |
| `user:references` | 64 位外键，**`NOT NULL`** |
| `user:references?` | 可空外键 |
| `user:references:admin_id` | 自定义列名外键 |
| `status:enum:draft,live,archived` | 枚举，可加 `!`/`^` |
| `price:decimal_len:10:2` | 精度与标度 |
| `tags:array:string` | 数组；元素可为 `string`/`int`/`big_int`/`float`/`double`/`bool` |

**唯一需要死记的不一致**：裸标量可空，但裸 `references` 是 `NOT NULL`，可空外键要写 `references?`。这是有意设计，很容易踩。

`^` 隐含 `!`：唯一列必然必填，所以 `string^` 同时是唯一且非空。没有 btree 索引的类型不能加 `^`：`bool`、`tstz`、`json`（请改用 `jsonb`）。

完整标量类型名：

`string` `text` `uuid` `bool` `date` `time` `date_time` `tstz` `json` `jsonb` `blob` `money` `decimal` `float` `double` `small_int` `small_unsigned` `unsigned` `big_unsigned` `int` `big_int`

每个模型自动带 `id` 主键，不要手动声明。

### `generate model` 或 `generate migration` 之后

```sh
cargo loco db migrate      # 应用迁移
cargo loco db entities     # 从新结构重新生成 src/models/_entities/
```

每次都要按顺序执行这两条。`_entities/` 来自当前数据库结构；在迁移并重新生成之前，模型没有刚声明的字段，而编译错误不会告诉你原因。

## 在生成器停止处继续

生成器给出的是正确但空壳的骨架。你的代码写在**它创建的文件内部**，不要写在旁边。

| 生成之后 | 要编辑的文件 | 写入内容 |
|---|---|---|
| `generate model posts` | `src/models/posts.rs` | `impl Model` 中的查询、`impl ActiveModel` 中的状态变更、`Validatable`、`before_save` |
| `generate controller` | `src/controllers/<name>.rs` | 处理器函数体；在已有 `routes()` 中加路由 |
| `generate worker` | `src/workers/<name>.rs` | 填充 `WorkerArgs`，实现 `perform` |
| `generate task` | `src/tasks/<name>.rs` | 实现 `run`，从传入的 `Vars` 读取参数 |
| `generate mailer` | `src/mailers/<name>.rs` 及其 `templates/` | 发送方法与 html/text/subject 模板 |
| `generate scaffold` | 模型**和**控制器 | 逻辑放模型，保持处理器瘦 |

由此得出两条规则：

- **永远不要手写生成器本会创建的文件。** 如果你正在手写 `src/workers/foo.rs`，停下并运行生成器。
- **永远不要手写 `mod` 行、路由注册或 `queue.register(...)`。** 缺了这些说明生成器没运行；手工补上只是掩盖问题，而不是修复问题。

生成器拒绝覆盖已有文件（`skip_exists`）。如果生成时名字写错，应删除文件**和**它注入的代码行，而不是在旁边再生成一个。

## 验证已接线

```sh
cargo loco routes          # 所有已注册路由；接口不在这里就不会被提供
cargo loco task --list     # 所有已注册任务
cargo loco scheduler --list # 所有调度任务
cargo loco doctor          # 配置与数据库可连接性
```

新增任何接口后都运行 `cargo loco routes`。它区分「处理器存在」和「处理器会运行」，只花一秒。

## 完成前

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

三条都要跑。`clippy -D warnings` 不是可选风格：Loco 应用应当在其下保持干净，警告经常意味着真实缺陷（未 await 的 future、被忽略的 `Result`）。

然后对照 `doctrine.md` 末尾按严重程度排序的坏味道清单检查自己的输出。前三项覆盖了大部分问题：实体直接序列化到响应、用 `tokio::spawn` 代替 worker、为 P1 表中已有的能力新增依赖。
