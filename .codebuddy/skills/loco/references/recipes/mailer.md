# 配方：发送邮件

绝不手写 SMTP 客户端，也不要新增 `lettre`——Loco 自带邮件器，并已把传输层接入 `AppContext`。

```sh
cargo loco generate mailer auth
```

这会创建 `src/mailers/auth.rs` 以及每种邮件对应的模板目录。

## 邮件器

```rust
#![allow(non_upper_case_globals)]

use loco_rs::prelude::*;
use serde_json::json;

use crate::models::users;

static welcome: Dir<'_> = include_dir!("src/mailers/auth/welcome");

pub struct AuthMailer {}
impl Mailer for AuthMailer {}

impl AuthMailer {
    /// # 错误
    /// 邮件发送失败时返回错误。
    pub async fn send_welcome(ctx: &AppContext, user: &users::Model) -> Result<()> {
        Self::mail_template(
            ctx,
            &welcome,
            mailer::Args {
                to: user.email.clone(),
                locals: json!({
                    "name": user.name,
                    "verifyToken": user.email_verification_token,
                    "host": ctx.config.server.full_url(),
                }),
                ..Default::default()
            },
        )
        .await?;
        Ok(())
    }
}
```

容易出错的点：

- `impl Mailer for AuthMailer {}`——trait 是空的，它存在的意义是让你能用 `Self::mail_template`。
- 模板通过 `include_dir!` 在编译期嵌入，因此 `include_dir!` 里的路径相对 crate 根目录，且构建时目录必须存在。
- 需要 `#![allow(non_upper_case_globals)]`，因为惯例是用模板目录名的小写命名这些静态变量。
- `mailer::Args` 支持 `..Default::default()`；通常只设置 `to` 和 `locals`。
- `locals` 是 `serde_json::Value`，其中的键就是模板要渲染的变量。

## 模板

```text
src/mailers/auth/welcome/
  subject.t
  html.t
  text.t
```

每个都是用 `locals` 渲染的 Tera 模板：

```text
欢迎 {{ name }}！

验证地址：{{ host }}/api/auth/verify/{{ verifyToken }}
```

## 调用

在控制器中一行即可，放在模型操作之后：

```rust
let user = users::Model::create_with_password(&ctx.db, &params).await?;
AuthMailer::send_welcome(&ctx, &user).await?;
```

对于慢速或对响应非关键的工作，应改为入队——在 `BackgroundWorker` 内发邮件，避免 SMTP 服务不稳定导致用户请求失败。见 `background-job.md`。

## 配置

`config/<env>.yaml`——邮件器代码中绝不用 `std::env::var`：

```yaml
mailer:
  smtp:
    enable: true
    host: localhost
    port: 1025
    secure: false
    # auth:
    #   user: <%= get_env(name="SMTP_USER", default="") %>
    #   password: <%= get_env(name="SMTP_PASSWORD", default="") %>
```

密钥通过**配置级环境变量插值**（`<%= get_env(...) %>`）进入应用，这是被认可的路径。应用代码直接读环境变量不是。

## 开发与测试

Loco 提供 stub 传输。在 `config/test.yaml` 中：

```yaml
mailer:
  stub: true
```

然后在请求测试中断言已投递的邮件，而不是启动真实 SMTP 服务器：

```rust
let deliveries = ctx.mailer.unwrap().deliveries();
assert_eq!(deliveries.count, 1);
assert!(deliveries.messages[0].contains("expected text"));
```

`Deliveries { count: usize, messages: Vec<String> }` 包含完整渲染后的邮件（含 header）。完整测试见 `testing.md`。
