# 配置与设置

`config/<env>.yaml` → `ctx.config`。**应用代码中永远不要出现 `std::env::var`。** 这比 Rails 刻意更严格：Loco 的配置是类型化、声明式的，临时读环境变量会绕过设置唯一可发现的位置。

## 环境

```text
config/
  development.yaml     `cargo loco start` 的默认配置
  test.yaml            测试框架使用
  production.yaml
```

由 `LOCO_ENV` 选择（未设置时为 `development`）。旁边同名的 `<env>.local.yaml` 会覆盖它，并已被 git 忽略——开发者的个人覆盖写在这里，不要写进提交的文件。

## 自定义设置

框架未定义的内容都放在自由格式的 `settings:` 键下。用 `ctx.config.settings::<T>()` 按类型读取；原始块是 `ctx.config.settings`（`Option<serde_json::Value>`），通常不需要直接碰它。

`config/development.yaml`：

```yaml
settings:
  base_url: http://localhost:5150
  link_ttl_days: 30
```

`config/production.yaml`：

```yaml
settings:
  base_url: https://sho.rt
  link_ttl_days: 365
```

不要在每个使用点逐字段读那个 `Value`。声明一次类型化结构体并反序列化：

```rust
// src/data/settings.rs（或 src/models/settings.rs，应用 crate 内任意位置）
#[derive(Debug, Clone, Deserialize)]
pub struct Settings {
    pub base_url: String,
    #[serde(default = "default_ttl_days")]
    pub link_ttl_days: u32,
}

const fn default_ttl_days() -> u32 { 30 }

impl Settings {
    /// # 错误
    /// `settings:` 与结构体不匹配时返回错误。
    pub fn from_context(ctx: &AppContext) -> Result<Self> {
        ctx.config.settings::<Self>()
    }
}
```

`Config::settings::<T>()` 把该块反序列化成 `T`。缺少 `settings:` 块会被当作空映射，因此只有当 `T` 有必填字段时才失败；给每个字段加 `#[serde(default)]` 后，块缺失也没问题。这样缺失或拼错的键会在使用点产生一个清晰错误，而不是变成 `None` 并在三层之后静默降级。

## 密钥

密钥同样属于配置——通过插值进入，而不是在代码里直接读环境变量：

```yaml
database:
  uri: <%= get_env(name="DATABASE_URL", default="sqlite://dev.sqlite?mode=rwc") %>

settings:
  stripe_key: '<%= get_env(name="STRIPE_KEY") %>'
  support_email: '<%= get_env(name="SUPPORT_EMAIL", default="") %>'
```

模板函数在配置加载时求值。代码仍然只读 `ctx.config`，因此只有一个地方知道某个值来自环境。没有 `default` 的 `get_env` 在变量未设置时会在启动时大声失败——这正是必填密钥想要的行为。

`<%= ... %>` 是配置分隔符。Tera 的 `{{ ... }}` 仍会渲染，但已弃用并在启动时打印警告。

**`settings:` 下所有模板字符串都要加单引号：`key: '<%= get_env(...) %>'`。** 模板先渲染，YAML 后解析；空值（`default=""` 或环境变量为空）会让 `key:` 后面什么都没有，YAML 会读成 `null`，`String` 字段随后以 `invalid type: null, expected a string` 加载失败。`0123`、`true`、`1e3` 这类值会变成数字或布尔。单引号能保持字符串类型；模板内部已使用双引号，所以用单引号即可。框架自己读取的数字和布尔（`port`、`max_connections`、`enable_logging`）不要加引号。包含 `: ` 或 ` #` 的值也需要引号。

密钥在 `production.yaml` 里写 `default=""` 通常是错的：它会用空密钥启动，而不是拒绝启动。生产环境不要写 default。

**永远不要把真实密钥提交到 `config/production.yaml`。** 使用插值。

## 各处如何访问配置

| 位置 | 方式 |
|---|---|
| 处理器 | `State(ctx): State<AppContext>` → `ctx.config` |
| 模型方法 | 需要配置时接受 `&AppContext`，而不是 `&DatabaseConnection` |
| worker | `self.ctx.config` |
| 任务 | `run` 的 `AppContext` 参数 |
| 邮件器 | 调用时传入的 `&ctx` |

如果模型方法只需要一个设置，优先把值作为参数传入，而不是把 `AppContext` 到处传递——模型保持可测试，处理器保留「设置从哪来」的知识。

## 缺少配置块不是错误

从未写的配置段不会失败，它们会退回到无副作用的默认值。SQLite 上 Loco 会在每个连接池连接上设置生产 PRAGMA（WAL、`busy_timeout`、`foreign_keys` 等）；要扩展或覆盖它们请用 `database.sqlite.pragmas:`（SQLite 队列用 `queue.pragmas:`），不要用 `run_on_start`，后者只作用于一个连接。`cache:` 是最常踩的坑：`loco new` 不写 `cache:` 块，所以 `ctx.cache` 是 `Null` 缓存，接受所有写入却什么都不返回，而且静默。见 `recipes/cache.md`。

通用规则：如果某个子系统「不工作」且没有日志，检查你实际运行的环境的 `config/<env>.yaml` 里是否有对应配置块，包括 `config/test.yaml`。

## 规则

- 应用代码中不出现 `std::env::var`。正要写它时，说明该值属于 `settings:` 并用 `get_env` 插值。
- 每个需要该设置的环境都要定义它。只出现在 `development.yaml` 的键，在生产环境会导致启动失败或静默默认值。
- 配置在边界处类型化——只反序列化一次 `settings`。
- `test.yaml` 很重要。测试需要的设置也必须在那里，否则请求测试会以像代码 bug 的方式失败。
