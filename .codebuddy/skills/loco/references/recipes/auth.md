# 配方：认证

Rails 用 `before_action :authenticate_user!`。Loco 没有继承，所以认证是**处理器签名中的 extractor**。类型系统会强制它：接受 `auth::JWT` 的处理器不可能在未认证时运行。

需要 `auth` feature（默认开启）。`auth` 来自 `loco_rs::prelude::*`。

## 有两个名为 `JWT` 的类型，不要混用

| 类型 | 是什么 |
|---|---|
| `loco_rs::controller::extractor::auth::JWT` | 放在处理器签名里的 **extractor**（写作 `auth::JWT`） |
| `loco_rs::auth::jwt::JWT` | **配置/签名**类型：`new(secret)`、`generate_token(...)`、`validate(...)` |

应用代码几乎总是要第一个，通过 `auth::JWT` 使用。

## 保护处理器

```rust
use loco_rs::prelude::*;

#[debug_handler]
async fn current(auth: auth::JWT, State(ctx): State<AppContext>) -> Result<Response> {
    let user = users::Model::find_by_pid(&ctx.db, &auth.claims.pid).await?;
    format::json(UserResponse::from(&user))
}
```

`auth.claims` 是 `UserClaims`——`pid` 加上你签发的自定义 claims。extractor 会在函数体执行前以 401 拒绝请求，所以不需要写「如果未登录」分支。

三种 extractor：

| Extractor | 用途 |
|---|---|
| `auth::JWT` | 只需要 claims |
| `auth::JWTWithUser<T>` | 需要已加载的用户；`T: Authenticable` |
| `auth::ApiToken<T>` | 通过用户的 `api_key` 做 API key 认证 |

**每个认证 extractor 都要求同一签名里有 `State<AppContext>`**，即使处理器从不使用 `ctx`。没有它 Axum 无法推断路由状态类型，构建失败信息既不会提到 auth 也不会提到 Loco：

```text
the trait bound `AppContext: FromRef<()>` is not satisfied
```

所以要绑定它然后忽略：

```rust
#[debug_handler]
async fn whoami(
    auth: auth::ApiToken<users::Model>,
    State(_ctx): State<AppContext>,
) -> Result<Response> {
    format::json(MachineIdentity::from(&auth.user))
}
```

`JWTWithUser` 省掉查询：

```rust
async fn current(
    auth: auth::JWTWithUser<users::Model>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    format::json(UserResponse::from(&auth.user))
}
```

## 让模型可认证

生成的认证脚手架已经做了这件事。它让 extractor 能找到用户：

```rust
#[async_trait]
impl Authenticable for Model {
    async fn find_by_api_key(db: &DatabaseConnection, api_key: &str) -> ModelResult<Self> {
        // ...
    }
    async fn find_by_claims_key(db: &DatabaseConnection, claims_key: &str) -> ModelResult<Self> {
        Self::find_by_pid(db, claims_key).await
    }
}
```

## 签发令牌

```rust
let jwt_secret = ctx.config.get_jwt_config()?;
let token = user
    .generate_jwt(&jwt_secret.secret, jwt_secret.expiration)
    .or_else(|_| unauthorized("unauthorized!"))?;
```

## 密码

使用 `loco_rs::hash`——绝不要新增 `argon2`、`bcrypt` 或 `rand`：

```rust
let hashed = hash::hash_password(&params.password)?;
let valid  = hash::verify_password(&params.password, &user.password);
```

`hash::random_string(len)` 用于生成令牌。

哈希属于模型（`Model::create_with_password`），不属于处理器。

## 配置

```yaml
auth:
  jwt:
    secret: <%= get_env(name="JWT_SECRET", default="...") %>
    expiration: 604800    # 秒
```

密钥通过配置的环境变量插值进入。处理器代码中绝不用 `std::env::var`。

令牌位置可配置——默认 bearer header，也可用 cookie 或查询参数。请查阅文档中 **How-to → JWT locations**，不要自己解析 header。

## 会话、OAuth 登录与记住我

`auth_session` feature 提供 `Session`、`CurrentUser<U>` 和 `MaybeCurrentUser<U>`；`auth_oauth` 增加 `/auth/{provider}` 路由（`cargo loco generate oauth github`）。`auth.session.store` 可取 `cookie`（默认）、`database` 或 `redis`，三种情况下处理器代码相同。会话需要可撤销时请选择服务端存储。

```rust
// 登录：renew() 轮换 id（防会话固定）；remember()? 设置长期 cookie
Ok((session.renew().set_user_id(pid).remember()?, format::redirect("/")?))
// 登出
Ok((session.clear(), format::redirect("/")?))
// 所有设备的会话与记住我令牌
loco_rs::auth::session_store::sign_out_everywhere(&ctx, &pid).await?;
```

- `store: cookie` 时设置 `remember_for`（秒）是启动错误：记住我需要服务端保存 series。`remember_for` 不大于 `ttl`（服务端空闲超时，默认 1 天；会话 cookie 没有 `Max-Age`，`max_age` 仅用于 cookie 存储）也是启动错误。`remember()?` 在 cookie 存储上会报错。`ttl: 0`、`remember_for` 超过 400 天、`remember_cookie_name` 等于 `cookie_name` 也都是启动错误。因 panic 或写入失败丢失轮换令牌会被视为盗用，并按设计把该用户所有设备登出。series 生命周期固定（轮换不会延长），重放旧令牌会登出所有设备。`redis` 存储需要单节点（不支持 Cluster）。
- `store: database` 需要 `with-db`；`redis` 需要 `cache_redis`。表在首次使用时创建。
- 服务端存储需要 `auth_session` 中间件：如果覆盖了 `Hooks::middlewares`，务必保留它。
- 登出后，`CurrentUser` 会把导航请求重定向到 `auth.session.sign_in_path?return_to=<path>`，其他请求返回 `401`。请用配置调整，而不是自定义 extractor：`navigational_formats`（默认 `[html]`，Hotwire 可加 `turbo_stream`）和 `return_to_param`。其他需求请覆盖 `SessionUser::on_signed_out(ctx, parts)`（对应 Devise 的 failure app）；默认回退是 `session::signed_out(parts, ctx)`。
- `/auth/{provider}?return_to=/path` 决定用户落地位置（仅允许本站路径；`auth.oauth.origin_param` 可改名）。不传时依次由 `SignIn::redirect_to`、`auth.oauth.after_sign_in_path`、本站 `Referer` 决定。绝不自行重定向到未经 `oauth::state::safe_return_to` 处理的 `return_to`。
- `OAuthHandler::on_failure(ctx, parts, failure)` 拿到回调请求的 `Parts`（header、视图引擎）。state cookie 是加密的（`auth_oauth` 会启用 `auth_session_encrypted`）。
- 测试中可用 `loco_rs::testing::prelude` 的 `sign_in(&mut request, &ctx, pid)` 在任何存储上登录，见 `recipes/testing.md`。

## 入站 webhook（GitHub、Stripe、另一个 Loco 应用）

不要在处理器里手写 `Hmac<Sha256>`，也不要用 `std::env::var` 读密钥。把它放到配置的 `webhooks:` 下，并使用 `SignedWebhook<S>`：

```yaml
webhooks:
  github:
    secret: <%= get_env(name="GITHUB_WEBHOOK_SECRET", default="") %>
  stripe:
    secret: <%= get_env(name="STRIPE_WEBHOOK_SECRET", default="") %>
    scheme: timestamped        # hmac（默认）| timestamped | loco
```

```rust
use loco_rs::prelude::*;

pub struct GitHub;
impl WebhookSource for GitHub {
    const NAME: &'static str = "github"; // `webhooks:` 下的键
}

async fn github(hook: SignedWebhook<GitHub>) -> Result<Response> {
    let event: serde_json::Value = hook.json()?;    // 不是 Json<T>：请求体已被消费
    let kind = hook.header("X-GitHub-Event");
    // ... 入队 worker，快速应答
    format::empty()
}
```

- 它会消费请求体：必须放在最后一个 extractor，不能与 `Json<T>` 同用。
- 签名缺失/错误或时间戳过期返回 401；header 无法解析返回 400；配置缺失或密钥为空返回 500。
- 请求测试中，`loco_rs::controller::extractor::webhook::sign(&config, body, now)` 返回应发送的 header。
- 如果应用启用了 CSRF（forgery protection）中间件，请把 webhook 路由排除：发送方无法提供 CSRF token。

## 用脚手架生成整套认证

用 SaaS/auth 起始模板新建的应用已经自带注册、登录、验证、忘记/重置密码和魔法链接，并包含模型方法、邮件器和请求测试。手写认证前先读 `examples/demo/src/controllers/auth.rs` 与 `examples/demo/src/models/users.rs`；它们是本文所有模式的参考实现。
