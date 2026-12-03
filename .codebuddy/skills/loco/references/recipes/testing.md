# 配方：测试

Loco 自带测试脚手架。`use loco_rs::testing::prelude::*;` 会给你应用启动、数据库和 HTTP 客户端——不要自己启动服务或建立连接。

## 请求测试

下面的 `myapp` 是**你的 crate 名**的占位符，即 `Cargo.toml` 中 `[package]` 下的 `name`。写错会得到 `cannot find module or crate`。

```rust
use loco_rs::testing::prelude::*;
use myapp::app::App;
use serial_test::serial;

#[tokio::test]
#[serial]
async fn can_register() {
    request::<App, _, _>(|request, ctx| async move {
        let response = request
            .post("/api/auth/register")
            .json(&serde_json::json!({
                "name": "loco",
                "email": "test@loco.com",
                "password": "12341234"
            }))
            .await;

        assert_eq!(response.status_code(), 200);

        // `ctx` 是真正的 AppContext，也可以断言持久化状态。
        let saved = users::Model::find_by_email(&ctx.db, "test@loco.com").await;
        assert!(saved.is_ok());
    })
    .await;
}
```

`request::<App, _, _>(...)` 启动应用，给你 HTTP 客户端和 `AppContext`，结束后清理。

**对涉及数据库的测试，`#[serial]` 不是可选项。** 没有它，并发测试会共享同一个数据库并相互干扰——这类不稳定现象看起来像真实 bug。

如果会话认证（`CurrentUser`）挡在后面，用 prelude 中的 `sign_in` 登录（对应 Devise 的 `sign_in user`），而不是提交登录表单或伪造 provider：

```rust
request::<App, _, _>(|mut request, ctx| async move {
    sign_in(&mut request, &ctx, user.pid.to_string()).await.unwrap();
    request.get("/dashboard").await.assert_status_ok();
    request.clear_cookies(); // 登出
})
```

## 断言邮件已发送

在 `config/test.yaml` 中设置 `mailer: { stub: true }` 后，没有任何邮件离开进程，每条消息都会被记录下来。从 context 读取即可——无需安装 mock，也无需启动 SMTP 服务器：

```rust
#[tokio::test]
#[serial]
async fn deactivating_emails_the_user() {
    request::<App, _, _>(|request, ctx| async move {
        // ... 执行应该发邮件的操作 ...

        let deliveries = ctx.mailer.unwrap().deliveries();
        assert_eq!(deliveries.count, 1);
        assert!(deliveries.messages[0].contains("your account is closed"));
    })
    .await;
}
```

`deliveries()` 返回 `Deliveries { count: usize, messages: Vec<String> }`，每条消息都是完整渲染后的邮件（含 header）。它在 `testing` feature 下可用，生成的应用已为测试启用该 feature。

`ctx.mailer` 是 `Option`——配置里没有 `mailer:` 块时为 `None`。因此这里 `.unwrap()` 失败意味着 `config/test.yaml` 缺了该配置块，而不是邮件没发出去。

## 模型测试

```rust
#[tokio::test]
#[serial]
async fn can_create_user() {
    let boot = boot_test::<App>().await.unwrap();
    seed::<App>(&boot.app_context).await.unwrap();

    let user = users::Model::create_with_password(&boot.app_context.db, &params).await;
    assert!(user.is_ok());
}
```

## 测试配置

`config/test.yaml` 让测试具有确定性：

```yaml
workers:
  mode: ForegroundBlocking     # 任务内联执行，不与断言竞态
mailer:
  stub: true                   # 捕获邮件而不是发送
database:
  dangerously_truncate: true   # 每次运行从干净状态开始
```

`ForegroundBlocking` 最重要。使用真实队列时，`perform_later` 会在任务运行前返回，断言会与任务竞态。

## Fixtures 与种子数据

把 YAML fixtures 放在 `src/fixtures/` 下，然后加载：

```rust
seed::<App>(&boot.app_context).await.unwrap();
```

## 快照

仓库约定使用 `insta`。要把所有非确定性内容脱敏——id、时间戳、令牌——否则快照每次运行都会失败：

```rust
use insta::{assert_debug_snapshot, with_settings};

with_settings!({filters => cleanup_user_model()}, {
    assert_debug_snapshot!(user);
});
```

`loco_rs::testing::prelude` 提供脱敏辅助函数（`cleanup_user_model`、`cleanup_date`、`cleanup_email`），请用它们而不是手写正则。

接受重新生成的快照前先检查 `.snap` diff，并删除残留的 `*.snap.new`。

## 运行

```sh
cargo test                       # 全部
cargo test --all-features
cargo test can_register          # 按名称运行单个测试
```

## 完成前

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

三条都干净才算完成。
