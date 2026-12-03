# 配方：控制器、路由与响应

```sh
cargo loco generate controller posts list show        # JSON 控制器 + 请求测试
cargo loco generate scaffold posts title:string!       # 模型 + 迁移 + DTO + CRUD 控制器
                                                       # 应用有 frontend/ 时还包括 React 页面
```

生成器写入文件**并**在 `src/app.rs` 注册它。Rust 没有自动加载——手写接线正是「处理器存在却 404」的成因。

生成器是自适应的，没有 kind 参数：`--html`/`--htmx` 会被拒绝，`--api` 不起任何作用。

## 服务端 HTML 页面（Tera）

1.0 中没有生成器输出视图。在 `--assets serverside` 创建的应用里手写页面：模板放到 `assets/views/<name>/<file>.html`（`ViewEngineInitializer` 加载 `assets/views/`），然后在接受 `ViewEngine` extractor 的处理器中渲染——生成的 `src/controllers/page.rs` 是可运行示例：

```rust
#[debug_handler]
async fn show(ViewEngine(v): ViewEngine<TeraView>) -> Result<Response> {
    format::render().view(&v, "posts/show.html", data!({ "title": "Hello" }))
}
```

用 `cargo loco generate controller <name> <action>` 生成路由，再替换处理器函数体，这样路由仍会在 `src/app.rs` 注册。

格式化文本要用内置的 Rails 视图辅助函数，不要手写代码。在模板中它们是过滤器：`{{ post.created_at | time_ago_in_words }} ago`、`{{ n | pluralize(word="comment") }}`、`{{ names | to_sentence }}`、`{{ place | ordinalize }}`、`{{ total | number_with_delimiter }}`、`{{ views | number_to_human }}`、`{{ a | distance_of_time_in_words(to=b) }}`。在 Rust 中（邮件器、JSON）同样的函数位于 `loco_rs::controller::views::helpers`。

## 控制器的形态

```rust
use loco_rs::prelude::*;

use crate::{models::posts, views::post::PostResponse};

#[debug_handler]
async fn list(State(ctx): State<AppContext>) -> Result<Response> {
    let posts = posts::Model::published(&ctx.db).await?;
    format::json(posts.iter().map(PostResponse::from).collect::<Vec<_>>())
}

#[debug_handler]
async fn show(Path(id): Path<i32>, State(ctx): State<AppContext>) -> Result<Response> {
    let post = posts::Model::find_by_id(&ctx.db, id).await?;
    format::json(PostResponse::from(&post))
}

#[debug_handler]
async fn create(
    State(ctx): State<AppContext>,
    Json(params): Json<CreateParams>,
) -> Result<Response> {
    let post = posts::Model::create(&ctx.db, &params).await?;
    format::json(PostResponse::from(&post))
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/posts")
        .add("/", get(list))
        .add("/", post(create))
        .add("/{id}", get(show))
}
```

`#[debug_handler]` 实际上不是可选项——没有它，不满足 Axum trait bound 的处理器会产生无法阅读的错误。

`State`、`Path`、`Json`、`Query`、`Form`、`Multipart`、`get`、`post`、`put`、`patch`、`delete`、`format`、`bad_request`、`unauthorized`、`not_found` 全部来自 `loco_rs::prelude::*`。不要从 `axum::` 导入它们——在控制器里伸手到 `axum::` 时，先查 `api-index.md` 的 prelude 列表。

## 构造路由

`Routes` 是构造器，两种写法等价：

```rust
let explicit = Routes::new().prefix("/api/posts").add("/", get(list));
let convenience = Routes::new().prefix("/api/posts").get("/", list);
```

还有 `Routes::at(prefix)`、`.nest(path, routes)`、`.merge(other)`、`.layer(l)`（路由组范围内的 tower layer）。

路径参数使用 Axum 0.8 的花括号语法：`/{id}`，不是 `/:id`。

## 响应——绝不序列化实体

对 `users::Model` 调 `format::json(user)` 会把密码哈希和 API key 发到线上。请渲染 `src/dtos/`（`scaffold` 放这里）或 `src/views/`（起始项目把认证响应放这里）中的响应类型：

```rust
// src/views/post.rs
use serde::{Deserialize, Serialize};
use crate::models::_entities::posts;

#[derive(Debug, Deserialize, Serialize)]
pub struct PostResponse {
    pub id: i32,
    pub title: String,
}

impl From<&posts::Model> for PostResponse {
    fn from(post: &posts::Model) -> Self {
        Self { id: post.id, title: post.title.clone() }
    }
}
```

### 分页列表

分页的线上结构由 Loco 拥有。不要自己写 envelope——带 `page`、`page_size`、`total_pages`、`total_items` 的结构体已经存在，手写的会悄悄改变客户端期待的响应体。

`PaginationQuery` 可直接从带默认值的查询字符串反序列化，因此可作为 extractor：

```rust
#[debug_handler]
async fn list(
    State(ctx): State<AppContext>,
    Query(pagination): Query<query::PaginationQuery>,
) -> Result<Response> {
    let res = query::paginate(&ctx.db, posts::Entity::find(), None, &pagination).await?;
    let results: Vec<PostResponse> = res.page.iter().map(PostResponse::from).collect();
    format::json(Pager::new(results, res.meta))
}
```

`paginate` 返回 `PageResponse { page: Vec<Model>, meta: PagerMeta }`，而 `res.meta` 正是 `Pager` 需要的 `PagerMeta`——把行映射成视图类型，meta 原样传过去即可。响应体是：

```json
{ "results": [ ... ], "pagination": { "page": 1, "page_size": 25, "total_pages": 4, "total_items": 87 } }
```

注意它序列化为 `pagination`，不是 `info`。过滤时把条件作为第三个参数传入：`query::paginate(&ctx.db, E::find(), Some(cond), &pagination)`。

### `format` 辅助函数

每个都返回 `Result<Response>`，所以处理器以其中之一结尾，不要包 `Ok(...)`：

| 辅助函数 | 签名 |
|---|---|
| `format::json(t)` | 任意 `T: Serialize` |
| `format::empty()` | 200，无响应体 |
| `format::empty_json()` | `{}` |
| `format::text(&str)` | `text/plain` |
| `format::html(&str)` | `text/html` |
| `format::yaml(&str)` | `application/yaml` |
| `format::redirect(to: &str)` | 重定向响应 |
| `format::view(&v, key, data)` | 通过视图引擎渲染 |
| `format::template(name, data)` | 按名称渲染模板 |

```rust
#[debug_handler]
async fn go(State(ctx): State<AppContext>, Path(slug): Path<String>) -> Result<Response> {
    let link = links::Model::find_by_slug(&ctx, &slug).await?;
    format::redirect(&link.url)
}
```

### 需要状态码、header、cookie 或 etag 时

`format::render()` 是构造器。链式调用修饰方法，再用同样的响应体方法收尾：

```rust
format::render()
    .status(StatusCode::CREATED)
    .header("x-request-id", &id)
    .json(LinkResponse::from(&link))
```

构造器上可用：`.status()`、`.header()`、`.etag()`、`.cookies()`，之后接终结方法 `.json()`、`.text()`、`.html()`、`.empty()`、`.view()`、`.template()`、`.redirect()` 或 `.redirect_with_header_key()`。

只有需要这些能力时才用 `render()`；普通情况用 `format::json(..)`。

### 实时更新（Turbo Streams）

Rails 的 `turbo_stream.*` 响应和 `broadcast_*_to` 位于 `loco_rs::controller::turbo`。不要手写 `<turbo-stream>` 标记，也不要只为推送 HTML 就新增 websocket crate。

```rust
use loco_rs::controller::turbo::{Broadcaster, TurboStream, TurboStreamRequest};

#[debug_handler]
async fn create(
    State(ctx): State<AppContext>,
    ViewEngine(v): ViewEngine<TeraView>,
    turbo: TurboStreamRequest,
    Form(params): Form<PostParams>,
) -> Result<Response> {
    let post = posts::Model::create_from(&ctx.db, &params).await?;
    let stream = TurboStream::prepend("posts", "")
        .render(&v, "posts/_post.html", data!({ "post": post }))?;
    Broadcaster::from_store(&ctx.shared_store)?.broadcast("posts", stream.clone());
    if turbo.0 {
        return Ok(stream.into_response());
    }
    format::redirect("/posts")
}
```

- `TurboStream::{append, prepend, replace, update, before, after, remove, refresh}`；用 `TurboStreams::new().push(..)` 一次返回多个。
- `TurboStreamRequest`（extractor）在 `Accept` 包含 `text/vnd.turbo-stream.html` 时为 `true`。Turbo 会在表单提交时发送它。
- 推送：在 `Hooks::after_context` 中把 `Broadcaster::default()` 放进 `ctx.shared_store`。在路由上提供 `Broadcaster::from_store(&ctx.shared_store)?.sse("posts")`，页面中放 `<turbo-stream-source src="/streams/posts">`。该路由要像其他处理器一样做鉴权。
- 广播只停留在单进程内。worker 只有在服务进程内运行时才能触达浏览器，多个应用进程之间不会扇出。
- Turbo 的 JS 来自布局中的 CDN `<script type="module">`，没有内置副本。

## 一个动作同时支持 HTML 或 JSON（`respond_to`）

Rails 的 `respond_to do |format|` 对应 `format::respond_to`。不要另写一个重复 HTML 逻辑的 `/api` 控制器：

```rust
#[debug_handler]
async fn show(
    Format(respond_to): Format,
    ViewEngine(v): ViewEngine<TeraView>,
    Path(id): Path<i32>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let post = Model::find_by_id(&ctx.db, id).await?;
    format::respond_to(&respond_to)
        .html(|| format::render().view(&v, "posts/show.html", data!({ "post": &post })))
        .json(|| format::json(PostResponse::from(&post)))
        .render()
}
```

只有选中的分支会运行；没有分支的格式返回 `406`。对于 `/posts/1.json` 或覆盖同一路由的 JSON 前缀（如 `/api/v1`），在 `config/<env>.yaml` 启用中间件即可——不需要额外路由：

```yaml
server:
  middlewares:
    respond_to:
      enable: true
      prefix: /api/v1
      extension: true   # /posts/1.json；默认关闭
      sign_in_path: /session/new
```

在这些路径上，重定向会返回 `{"ok":true,"redirect":to}`，重定向到 `sign_in_path` 会返回 `401`，只有 HTML 的动作会返回 `406`。选一个没有任何路由使用的前缀：起始项目把路由挂在 `/api`，所以 `prefix: /api` 会把它们隐藏。在此中间件之后添加的中间件看到的是未剥离的路径；不要在那里按路径做路由守卫。

## 错误

处理器返回 `loco_rs::Result<Response>`。用 `?`。`ModelError` 会自动转成 `Error`，所以模型调用只需 `.await?`。

返回类型化错误才能得到正确状态码：

```rust
return bad_request("title is required");
return unauthorized("bad token");
return not_found();
```

`Error::string("...")` 会产生 **500**。把它用于客户端错误是 bug。处理器中绝不用 `.unwrap()` 或 `.expect()`——panic 会导致连接断开，而不是 500。

### 模型调用上的裸 `?` 已经返回了什么

`ModelError` 有自己的状态码映射，所以大多数错误处理就是*什么都不写*。加 `match` 前先知道你会得到什么：

| 模型返回 | 状态码 | 响应体 |
|---|---|---|
| `ModelError::EntityNotFound` | **404** | `{"error": "not_found", ...}` |
| `ModelError::EntityAlreadyExists` | **409** | `{"error": "conflict", ...}` |
| `ModelError::Validation(..)` | **400** | 逐字段校验错误 |
| `ModelError::DbErr`、`Jwt`、`Any`、`Message` | **500** | 通用信息，不泄露细节 |

```rust
// 404 已经正确，无需添加任何处理。
let user = users::Model::find_by_pid(&ctx.db, &pid).await?;
```

**重复项默认返回 409，不是 400。** 如果 API 契约要求冲突返回 400，必须显式说明——`?` 不会这么做：

```rust
match users::Model::find_by_pid(&ctx.db, &pid).await {
    Err(ModelError::EntityAlreadyExists) => bad_request("that slug is taken"),
    other => other?,
};
```

只有需要不同于上表的状态码或消息时才匹配具体变体。复述框架已经应用的映射，是 Loco 处理器中最常见的冗余错误处理。

## 参数

定义参数结构体，派生 `Deserialize`，然后 extract。校验属于模型（`Validatable`），不是处理器里的内联 `if`：

```rust
#[derive(Debug, Deserialize)]
pub struct CreateParams {
    pub title: String,
    pub content: String,
}
```

## 检查工作

```sh
cargo loco routes      # 所有实际注册的路由
```

如果列表里没有你的处理器，说明它从未接入 `src/app.rs`。
