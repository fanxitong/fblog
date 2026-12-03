# 缓存

用 `ctx.cache`。绝不用 `OnceLock` 里的 `HashMap`，也不要直接用 `moka` 或 `lru`——Loco 已经封装了它们。

## 陷阱：默认缓存是黑洞

`CacheConfig` 默认是 **`Null`**。`Null` 缓存接受所有写入、什么都不存，每次读取都返回 `None`。代码能编译，测试能通过，但什么都没缓存。

**`loco new` 不会写 `cache:` 块**，所以新应用默认是 `Null` 缓存，直到你在**每个关心的环境**加上它，包括 `config/test.yaml`：

```yaml
cache:
  kind: InMem
  max_capacity: 33554432      # 字节；可选，默认 32 MiB
```

缓存「不工作」时，先检查这个块是否存在，再去调试 key。

`cache_inmem` 已在 loco-rs 的**默认 features** 中，`InMem` 不需要改 `Cargo.toml`。Redis 需要：

```toml
loco-rs = { version = "1.1", features = ["cache_redis"] }
```

```yaml
cache:
  kind: Redis
  uri: <%= get_env(name="REDIS_URL", default="redis://127.0.0.1") %>
```

也可以把缓存放在应用自己的数据库中，无需 Redis，也无需启用额外 feature（`with-db` 是默认 feature）。这相当于 Solid Cache：

```yaml
cache:
  kind: Database          # Postgres 或 SQLite
  sweep_every: 100        # 可选：每 N 次写入清理过期行（0 = 从不）
  sweep_batch: 1000       # 可选：每次最多清理 N 行
```

条目存放在 `loco_cache` 表中，Loco 首次使用时自动建表——不要为它写迁移。过期条目会立即被读成不存在，行会在之后批量删除。读取是一次查询，所以每次请求都要读的值应保留 `InMem`。

开发和分析用 `InMem`。生产中一旦有多个进程——内存缓存是进程私有的，两个 Web worker 拥有两份不同缓存，彼此看不到对方的条目——就改用 `Database`（少一个服务）或 `Redis`。

## API

全部在 `ctx.cache` 上，全部是 `async`。

| 方法 | 用途 |
|---|---|
| `get::<T>(key)` | 未命中返回 `Ok(None)`，不是错误 |
| `insert(key, &value)` | 存储，无过期时间 |
| `insert_with_expiry(key, &value, duration)` | 带 TTL 存储 |
| `get_or_insert(key, fut)` | 读取，未命中则计算并存储 |
| `get_or_insert_with_expiry(key, duration, fut)` | 同上，带 TTL |
| `contains_key(key)` | 只判断存在，不反序列化 |
| `remove(key)` | 使单条失效 |
| `clear()` | 使全部失效 |
| `ping()` | 驱动健康检查 |

值会被序列化，因此 `T` 需要实现 `Serialize` + `DeserializeOwned`。实体 `Model` 同时满足。

## 常见形态

热点查询使用 read-through，并带 TTL：

```rust
impl Model {
    /// # 错误
    /// slug 不存在时返回 `ModelError::EntityNotFound`。
    pub async fn find_by_slug(ctx: &AppContext, slug: &str) -> ModelResult<Self> {
        let key = format!("link:{slug}");
        let found = ctx
            .cache
            .get_or_insert_with_expiry(&key, Duration::from_secs(300), async {
                links::Entity::find()
                    .filter(links::Column::Slug.eq(slug))
                    .one(&ctx.db)
                    .await?
                    .ok_or(ModelError::EntityNotFound)
            })
            .await?;
        Ok(found)
    }
}
```

传给 `get_or_insert*` 的闭包是 **future**，其 `Output` 必须与调用返回的 `Result` 类型一致。不一致会产生冗长且无用的 trait bound 错误——见 `errors.md`。

## 规则

- **缓存放在模型里，不是处理器里。** 处理器只请求链接；它是否来自缓存是模型的事。会拼缓存 key 的处理器是胖控制器。
- **给 key 加命名空间**——用 `link:{slug}`，不要用 `{slug}`。应用内所有内容共享同一个扁平 key 空间。
- **写入时失效。** 改变某行的状态变更应删除对应 key。没有失效机制的 read-through 缓存会在 TTL 内提供旧数据，这是只会在生产中出现、测试中发现的 bug。
- **绝不要缓存携带密钥的整个实体。** `users::Model` 含密码哈希和 API key；应缓存 id 或视图结构体。
- **缓存不是数据库。** 任何无法从数据库重算的东西都不属于缓存——每条缓存随时可能消失。
