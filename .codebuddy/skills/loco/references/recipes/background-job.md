# 配方：后台任务

Loco 的 `BackgroundWorker` 对应 Rails 的 Active Job。当 HTTP 请求必须在工作完成前返回时使用它：发邮件、生成缩略图、调用慢速第三方、 fan-out webhook。

**`tokio::spawn` 永远不是替代方案。** spawn 出来的 future 不持久、不重试、不可观测，并随进程退出而消失。想用它时，实际需要的是 worker。

```sh
cargo loco generate worker onboarding
```

## worker

```rust
use loco_rs::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::users;

pub struct OnboardingWorker {
    pub ctx: AppContext,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct OnboardingWorkerArgs {
    pub user_id: i32,
}

#[async_trait]
impl BackgroundWorker<OnboardingWorkerArgs> for OnboardingWorker {
    fn build(ctx: &AppContext) -> Self {
        Self { ctx: ctx.clone() }
    }

    async fn perform(&self, args: OnboardingWorkerArgs) -> Result<()> {
        let user = users::Model::find_by_id(&self.ctx.db, args.user_id).await?;
        tracing::info!(user_id = user.id, "正在执行引导流程");
        Ok(())
    }
}
```

参数必须实现 `Serialize + Deserialize`——它们会被持久化到队列，所以传递**标识符，而不是对象**。发送整个 `Model` 会让 worker 基于过期快照工作；发送 `user_id` 并重新加载。

生成器会在 `src/app.rs` 注册它：

```rust
async fn connect_workers(ctx: &AppContext, queue: &Queue) -> Result<()> {
    queue.register(workers::onboarding::OnboardingWorker::build(ctx)).await?;
    Ok(())
}
```

## 入队

```rust
OnboardingWorker::perform_later(&ctx, OnboardingWorkerArgs { user_id: user.id }).await?;
```

`perform_later` 返回 `Result<String>`，即任务 ID。另有 `perform_later_with_priority(ctx, args, Some(priority))`。

要 fan out 大量任务，应一次调用入队，而不是循环：

```rust
// 一次往返、一个事务，在所有后端上都是原子的；按输入顺序返回每个任务的 id
let job_ids = OnboardingWorker::perform_all_later(&ctx, args_list).await?;

// 同样，但为每个任务指定优先级（None = 默认）
OnboardingWorker::perform_all_later_with_priority(
    &ctx,
    vec![(a, Some(100)), (b, None)],
)
.await?;
```

循环调用 `perform_later` 入队 N 个任务会产生 N 次往返，且其中一个失败时队列会只填了一半。

可选的 trait 方法：

```rust
fn queue() -> Option<String> { Some("critical".to_string()) }
fn tags() -> Vec<String> { vec!["email".to_string()] }
```

## 唯一任务

要合并同一工作的重复入队（webhook 风暴、「重算 X」触发器），带 key 入队：

```rust
// perform_later_unique(ctx: &AppContext, args: A, key: String) -> Result<String>
OnboardingWorker::perform_later_unique(
    &ctx,
    OnboardingWorkerArgs { user_id: user.id },
    format!("onboarding:{}", user.id),
)
.await?;
```

当同一 worker、同一 key 的任务仍在**队列中**时，重复调用不会新增任务，而是返回该任务 ID。任务一旦开始运行，新任务可以入队，因此运行期间到达的工作不会丢失。唯一索引保证这一点，并发调用者共享同一个任务。仅支持 Postgres 与 SQLite 队列；Redis 返回错误。在 `ForegroundBlocking` / `BackgroundAsync` 模式下它的行为与 `perform_later` 相同。更底层形式是 `queue.enqueue_unique(class, queue, args, tags, priority, key)`。

重试也遵循该规则。唯一任务失败、或被 reaper 捞起时，如果同 key 的孪生任务已在队列中，它会被取消而不是重新入队，因为孪生任务会完成同样的工作。`retry_failed` 会让这类任务保持 `failed`。

## 重试：返回 `Err`，在 worker 上设置策略

带 `tokio::time::sleep` 和计数器的循环即便没有新增依赖，也是错的——它会占住 worker 槽位、重启后丢失状态，并在计数耗尽时静默吞掉失败。**返回 `Err`，让队列重试。** 重试策略是 worker 上两个可选 trait 方法：

```rust
fn max_retries() -> u32 { 5 }              // 默认 0：第一次失败即终态
fn retry_backoff() -> std::time::Duration { // 默认 5 秒；每次重试翻倍，上限 1 小时
    std::time::Duration::from_secs(10)
}
```

仅支持 Postgres 与 SQLite 队列，且处于 `BackgroundQueue` 模式。在 Redis 上注册 `max_retries() > 0` 的 worker 是错误。

## 已完成任务堆积

Postgres 与 SQLite 队列会永久保留已完成任务。设置 `retention` 来删除它们；各状态都是可选的，`queued`/`processing` 永远不会被触碰：

```yaml
queue:
  kind: Postgres
  retention:
    completed_days: 7
    failed_days: 30
```

## 长任务与 reaper

队列配置中启用 `reaper` 后，卡在 `processing` 超过 `age_minutes` 的任务会被重新入队，假设其 worker 已死亡。运行中的任务会自动心跳（每个 `age_minutes` 心跳四次），所以仍然存活的长任务不会被回收。无需编写心跳代码，只需设置 reaper：

```yaml
queue:
  kind: Postgres
  reaper:
    age_minutes: 10
    interval_seconds: 60
```

## 执行模式

`config/<env>.yaml` 决定任务是在进程内运行还是通过真实队列运行：

```yaml
workers:
  mode: BackgroundQueue     # BackgroundAsync | ForegroundBlocking
```

| 模式 | 行为 | 用途 |
|---|---|---|
| `BackgroundQueue` | 持久化到 Redis/Postgres/SQLite，由 worker 进程处理 | 生产 |
| `BackgroundAsync` | 进程内异步，不持久 | 简单开发环境 |
| `ForegroundBlocking` | 同步内联执行 | 测试——让断言确定 |

启动 worker 进程：

```sh
cargo loco start --worker      # 只启动 worker
cargo loco start --server-and-worker
cargo loco start --all         # 服务 + worker + `scheduler:` 任务
```

普通 `cargo loco start` 只启动服务：在 `BackgroundQueue` 模式下它只入队，没有进程执行任务。如果任务入队却从不执行，通常原因是 worker 进程没启动，而不是代码 bug。请把正确命令写进 README 和 Procfile/Dockerfile。

打开事务的任务会持有一个连接池连接直到提交，包括在等待 HTTP 调用或锁（`pg_advisory_xact_lock`）期间。每个并发运行的任务都可能占用一个连接，因此 `database.max_connections` 应大于最大并发任务数加 Web 服务器所需连接数，并尽可能把慢网络 I/O 放到事务外。连接池过小会表现为 `connection pool timed out`（默认 `connect_timeout` 为 500ms），而且出现在与任务无关的请求上。

## 测试

在 `config/test.yaml` 中设置 `ForegroundBlocking`，让 `perform_later` 在断言前完成。否则测试会与队列竞态。
