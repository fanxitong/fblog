# 编译器报错时

本文把症状映射到原因。Loco 的失败模式范围很窄且重复——在 Loco 应用里遇到的大多数编译错误都对应下面某一条。改代码前先查这里，因为猜错会浪费好几轮，而且错误信息经常指向错误方向。

## 停止规则

**同一个错误尝试三次仍没有变化，说明原因不是你以为的那个。** 停下编辑，改做下面一件事：

1. 重读完整错误文本，包括 `help:` 行——Rust 经常把修复方法打印出来，而这一行最容易被跳过。
2. 在 `api-index.md` / `sea-orm-index.md` 中查你调用的符号。如果查不到，它就是不存在，改多少次都没用。
3. 读起始应用里的可运行示例（`starter-app.md` 有索引）。

反复修改同一处调用是 Loco 会话中最大的轮次浪费，几乎总是下面两个原因之一：缺少 trait import，或方法根本不存在。

## 1. Sea-ORM：`no method named X found` — trait 不在作用域内

**这是最常见的 Loco 编译错误。** Sea-ORM 的查询接口几乎全是 trait 方法，你想调用的方法在 trait 上，而不是看起来属于的那个类型上。trait 未导入时方法不可见，错误会说它不存在。

```text
error[E0599]: no method named `load_many` found for struct `Vec<posts::Model>`
help: trait `LoaderTrait` which provides `load_many` is implemented but not in scope
  1 + use sea_orm::LoaderTrait;
```

**`help:` 行就是修复方法，务必阅读。** Rust 会指出缺失的 trait；补 import，而不是改调用。

`loco_rs::prelude::*` 重新导出了写查询所需的全部 Sea-ORM trait，因此正常过滤、排序、分页、构造条件时不应遇到这个问题：

| prelude 已包含，无需 import | 需要显式 import |
|---|---|
| `ColumnTrait`、`EntityTrait`、`ModelTrait` | `RelationTrait`、`JoinType`：关联查询 |
| `ActiveModelTrait`、`ActiveModelBehavior`、`IntoActiveModel` | `LoaderTrait`：预加载关联行 |
| `QueryFilter` — `.filter()` | `FromQueryResult`：自定义行结构体 |
| `QueryOrder`、`Order` — `.order_by*()` | `IntoCondition` |
| `QuerySelect` — `.limit()`、`.offset()`、`.column()` | `Iterable`：枚举 `Column` |
| `PaginatorTrait` — `.paginate()`、`.count()` | `ExprTrait`：见下文 |
| `Condition`、`Expr` | |
| `ConnectionTrait`、`TransactionTrait` | |
| `Set`、`ActiveValue`、`DbErr`、`DatabaseConnection` | |

查询构造方法缺失时，先拿拼写去 `sea-orm-index.md` 核对，再加 import——prelude 几乎肯定已经包含该 trait。

**生成的模型文件是例外：它们不导入 Loco prelude。** `src/models/<name>.rs`（由 `cargo loco db entities` 生成）以 `use sea_orm::entity::prelude::*;` 开头，而 Sea-ORM 的 entity prelude 范围窄得多。你加到该文件的 `impl Model` / `impl ActiveModel` / `impl Entity` 块里的代码会遇到：

```text
error[E0599]: no method named `into_active_model` found for struct `_entities::repos::Model`
```

| entity prelude 缺少 | 在模型文件中补充 |
|---|---|
| `IntoActiveModel` — `.into_active_model()` | `use sea_orm::IntoActiveModel;` |
| `QueryOrder` / `QuerySelect` — `.order_by_*()`、`.limit()` | `use sea_orm::{QueryOrder, QuerySelect};` |
| `TransactionTrait` — `.begin()` | `use sea_orm::TransactionTrait;` |
| 裸 `Set` | `use sea_orm::ActiveValue::Set;` |

只导入文件实际用到的内容（未使用的 import 会产生警告，生成的应用应保持零警告）。同样的规则适用于没有通配导入 `loco_rs::prelude::*` 的测试文件：作用域中没有 `EntityTrait` 时，`Entity::find()` 会报「`Entity` is not an iterator」（E0599），因为 `find` 被解析成了 `Iterator::find`。补 `use loco_rs::prelude::*;` 或 `use sea_orm::EntityTrait;`。

**`ExprTrait` 是唯一例外，不要在整个模块里通配导入。** 它是 `impl<T> ExprTrait for T`，文件顶部写 `use sea_orm::ExprTrait;` 会影响其中所有值：`n.max(1)` 会编译失败，`n.eq(&3)` 会悄悄返回 `Expr` 而不是 `bool`，因为它的接收者是 `self`，而 `PartialEq::eq` 接收 `&self`。确实需要时，只在那个函数内部导入。通常并不需要——见下一节。

## 2. 想要查询却在构造表达式

动用 `Expr::` 通常说明下沉了一层。Loco 提供条件构造器，Sea-ORM 把比较方法放在列上：

```rust
// 错误的层级：sea-query 表达式构造
Expr::expr(Func::lower(Expr::col(users::Column::Name))).like(&pattern)

// 正确：列自身的比较方法
users::Column::Name.contains(&pattern)      // 不区分大小写的 LIKE %..%
users::Column::Email.eq(&email)
users::Column::Name.starts_with(&prefix)

// 或者 Loco 的条件构造器，框架自己的模型正是这么用
model::query::condition().eq(users::Column::Email, email).build()
```

`ColumnTrait`（在 prelude 中）提供 `eq`、`ne`、`gt`、`lt`、`gte`、`lte`、`like`、`contains`、`starts_with`、`ends_with`、`is_in`、`is_null`、`between`。使用其他方法前先查 `sea-orm-index.md`。

## 3. 处理器报 `the trait bound ... is not satisfied` — 加 `#[debug_handler]`

Axum 把处理器签名问题报成一堵难以阅读的 trait bound 墙，而且不指出有问题的类型。

```rust
#[debug_handler]                    // <- 每个处理器都要加
async fn show(State(ctx): State<AppContext>, Path(id): Path<i32>) -> Result<Response> {
```

`debug_handler` 在 `loco_rs::prelude` 中。加上后错误会指出真正的问题，不加就只能猜。常见根因：

- 消费请求体的 extractor 不在最后（`Json<T>`、`Form<T>`、`Multipart` 必须放在参数列表**末尾**）；
- 返回类型不是 `Result<Response>`；
- 某个参数类型根本不是 extractor。

## 4. `the router state is not inferred` 或状态类型不匹配

`Routes` 中的每个处理器都必须接受 `State(ctx): State<AppContext>`，即使不用 `ctx`。Axum 从处理器推断路由状态类型；只要有一个处理器没写，整个路由就无法通过类型检查，而错误会指向路由而不是那个处理器。

## 5. `only traits defined in the current crate can be implemented for types defined outside of the crate`（E0117）

你写了 `impl From<SomeLocoType<T>> for YourType`，但 `YourType` 是外部类型的别名。别名不是新类型，它就是那个外部类型。

请在 `src/views/` 中定义真正的结构体，或改写自由函数来构造响应，而不是实现 `From`。

## 6. `?` 无法把 `loco_rs::Error` 转成 `ModelError`

```text
error[E0277]: `?` couldn't convert the error to `ModelError`
    the trait `From<loco_rs::Error>` is not implemented for `ModelError`
```

模型方法按惯例返回 `ModelResult<T>`，而转换是单向的：`Error: From<ModelError>`，反过来没有。因此模型方法一调用返回 `loco_rs::Result` 的**框架**辅助函数（常见是分页辅助函数），`?` 就失效了。

```rust
// 编译不过：query::paginate 返回 Result，而方法承诺 ModelResult
pub async fn search(..) -> ModelResult<query::PageResponse<Self>> {
    Ok(query::paginate(db, Entity::find(), Some(cond), pagination).await?)
}

// 正确：返回与辅助函数相同的 Result
pub async fn search(..) -> Result<query::PageResponse<Self>> {
```

`ModelResult` 用于失败原因属于模型失败的方法：未找到、已存在、校验失败。主要是在调用框架的方法应返回 `Result`，让调用方的 `?` 处理其余部分。

**不要过度推广。** 这只是针对框架辅助函数的狭窄逃生口，不是新惯例：

- 只调用 **Sea-ORM** 的方法（`count`、`find`、`insert`）保持 `ModelResult`。`DbErr` 能干净地转成 `ModelError`，`?` 可用，没有任何理由改签名。
- 模型方法接受 **`&DatabaseConnection`，绝不接受 `&AppContext`**。起始应用里的每个查询方法都如此。为了绕过签名问题去接 `&ctx`，会把队列、邮件器、存储和缓存拖进模型层，只为跑一条查询。

唯一能合理化放宽模型方法返回值的情况，是调用了返回 `Result` 且没有 `ModelError` 版本的框架辅助函数。

## 7. 模型没有你刚加的字段

你运行了 `cargo loco generate model` 或 `generate migration`，但实体里没有该字段。

```sh
cargo loco db migrate      # 把迁移应用到数据库
cargo loco db entities     # 从数据库重新生成 _entities/
```

`src/models/_entities/` 来自当前数据库结构，不是来自迁移文件。这两条命令都运行前，该字段在 Rust 中不存在。手改 `_entities/` 加字段看似有效，下次重新生成时会被清除。

## 8. 看起来公开的私有模块路径

`api-index.md` 由 rustdoc 生成，列出的是真实符号，但文档里出现的路径不一定能 import。如果导入时报「module is private」，说明该类型在别处重新导出了，通常是 prelude 或父模块。请从 `loco_rs::prelude::*` 或父模块导入，而不是从定义路径导入。

## 9. 接口能编译，却返回 404

说明它没有接线。`cargo loco routes` 列出实际提供的路由；如果路径不在其中，控制器的 `routes()` 没有在 `src/app.rs` 注册。

这正是「生成而不是手写」所避免的问题。修复方式不是手工补注册，而是查清生成器为什么没运行。

同样的失败形态也适用于 worker（没在 `connect_workers` 注册，`perform_later` 无处可去）和任务（不出现在 `cargo loco task --list`）。

## 10. 裸 SQL：`expected &_, found Statement`（E0308），随后 `Statement: StatementBuilder is not satisfied`（E0277）

```text
error[E0308]: mismatched types
    expected `&_`, found `Statement`
error[E0277]: the trait bound `Statement: StatementBuilder` is not satisfied
```

Sea-ORM 2 中，`ConnectionTrait::execute`、`query_all` 和 `query_one` 接受 `&impl StatementBuilder`：也就是查询构造器（`Query::select()`、实体的 `Select`），而不是裸 `Statement`。加 `&` 修好第一个错误后会产生第二个。裸 SQL 有专门的方法，按值接收 `Statement`：

```rust
let stmt = Statement::from_sql_and_values(
    db.get_database_backend(),
    "UPDATE jobs SET status = $1 WHERE id = $2",
    [status.into(), id.into()],
);
db.execute_raw(stmt).await?;                 // 不是 execute(stmt)
let rows = db.query_all_raw(stmt).await?;    // 不是 query_all(stmt)
let row = db.query_one_raw(stmt).await?;     // 不是 query_one(stmt)
```

`sea-orm-index.md` 在 `ConnectionTrait` 下列出了所有这些方法；第二次猜之前先读它。

## 不是代码问题的失败

调试生成的应用前先排除这些情况——它们产生的错误看起来都像你写的代码有缺陷：

| 症状 | 原因 |
|---|---|
| 新应用编译出现类型错误 | 安装的 `loco` CLI 比依赖的 `loco-rs` 版本旧 |
| 数据库测试报 socket/连接错误 | 没有可连接的数据库，`cargo loco doctor` 会直接说明 |
| 构建以 `killed` / `stopped` 结束且无错误 | 内存不足，减少并行构建任务后重试 |
| `couldn't read .../out/bindgen.rs: No such file` | 之前的构建被中途杀掉，留下了不完整的 target 目录 |

`cargo loco doctor` 用一个命令就能检查环境方面的问题。先运行它，再假定代码有错。
