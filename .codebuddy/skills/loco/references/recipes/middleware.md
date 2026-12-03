# 配方：中间件

Rails 通过 `before_action` 把横切行为放进 `ApplicationController`。Rust 没有类继承，Loco 把它拆成两部分：

- **每请求的基础设施**（CORS、压缩、超时、限流、日志）是**中间件**，在 `config/<env>.yaml` 中配置，而不是写代码。
- **每个处理器的要求**（「必须登录」）是处理器签名中的 **extractor**。见 `auth.md`。

Loco 自带 14 个内置中间件，每个都实现 `MiddlewareLayer`，并配置在 `server.middlewares.<key>` 下。

## 造成大多数中间件 bug 的两个陷阱

### 1. 顺序是 LIFO

中间件按配置顺序应用，但 Axum 的 `Router::layer` 会把**已有**路由器包装成**外层**。因此：

> 最后添加的中间件最先接触外部世界。

入站请求按列表的**相反**顺序穿过中间件栈——先 `powered_by`，最后 `limit_payload`（紧接着你的处理器）——响应则沿反方向返回。推理「哪个中间件先看到请求」时，要把列表倒过来。

### 2. 只要写下 key 就会翻转默认值

每个中间件都是 `Option<T>`。key **不存在**时，框架自身的默认值生效——`catch_panic`、`etag`、`logger`、`request_id` 以及（生产环境之外）`fallback` 默认是**启用**的。

一旦写下 key，哪怕只是空映射 `etag: {}`，结构体的 `#[serde(default)]` 就会接管，把 `enable` 解析为 `false`。

```yaml
# 会静默禁用 etag：
etag: {}

# 正确写法：
etag:
  enable: true
```

**除非同时显式设置 `enable`，否则不要写中间件的 key。**

## 配置

```yaml
server:
  middlewares:
    limit_payload:
      enable: true
      body_limit: 5mb          # 或 "disable"
    cors:
      enable: true
      allow_origins: ["https://example.com"]
      allow_headers: ["*"]
      allow_methods: ["GET", "POST"]
      allow_credentials: false
      max_age: 3600
    timeout_request:
      enable: true
      timeout: 5000            # 毫秒
    compression:
      enable: true
    secure_headers:
      enable: true
      preset: github           # github | owasp | empty
    static:
      enable: true
      must_exist: true
      folder:
        uri: "/static"
        path: "assets/static"
      fallback: "assets/static/404.html"
    spa:                       # 前端构建产物，与 `static` 并列
      enable: true
      uri: "/app"              # "/" = 任何未匹配路由
      path: "frontend/dist"    # 客户端路由返回 index.html，文件缺失返回 404
    remote_ip:
      enable: true
      source: RightmostXForwardedFor
```

## 表单与 CSRF：`forgery_protection`

对应 Rails 的 `protect_from_forgery`。默认关闭；服务端渲染起始项目会启用。它会以 `403` 拒绝跨站 `POST`/`PUT`/`PATCH`/`DELETE`。不要手写 CSRF 层或为此新增 crate。

```yaml
forgery_protection:
  enable: true
  mode: header             # header（默认）| token
  exempt: ["/api/webhooks/"]   # 永远不检查的路径前缀
  trusted_origins: []      # 例如 "https://admin.example.com"
```

- `header` 模式检查 `Sec-Fetch-Site`，再拿 `Origin` 与 `Host` 比较。表单无需改动。两个 header 都没有的请求（curl、服务间调用）会通过。
- `token` 模式对应 Rails 的 authenticity token，需要 `auth_session` feature。模板在每个 `<form>` 内调用 `{{ csrf_field() }}`，或在布局中放 `{{ csrf_meta_tags() }}` 并由 JS 发送 `X-CSRF-Token`。`{{ csrf_token() }}` 是裸值。处理器使用 prelude 中的 `CsrfToken` extractor 并调用 `.masked()`。生产环境未设置 `auth.session.secret` 会启动失败。token 模式同样会执行 `header` 检查。
- 表单请求体按应用级 `limit_payload` 读取，先于任何单路由限制。更大的上传应把 token 放在 `X-CSRF-Token`，或加入 `exempt`。
- webhook 或使用 bearer token 的 API 收到 `403 cross_site_request` 时应加入 `exempt`，而不是关闭 `enable`。

完整目录——每个 key、类型与真实默认值——见文档 **Reference → Middleware catalog**。自创 key 前先查那里；未知 key 会被静默忽略，拼错既不会报错也不会生效。

## 把 layer 限定到某个路由组

`Routes` 可直接接受 tower layer，只作用于该组：

```rust
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/admin")
        .layer(SomeLayer::new())
        .add("/", get(index))
}
```

## 自定义中间件

实现 `MiddlewareLayer`：

```rust
pub trait MiddlewareLayer {
    fn name(&self) -> &'static str;
    fn is_enabled(&self) -> bool { true }
    fn config(&self) -> serde_json::Result<serde_json::Value>;
    fn apply(&self, app: AXRouter<AppContext>) -> Result<AXRouter<AppContext>>;
}
```

动手前先查目录。十有八九你想要的行为是某个还没找到的内置能力；自定义一个重复的内置层属于 P1 违规。

## 验证

```sh
cargo loco routes      # 显示已注册路由
cargo loco doctor      # 配置检查
```
