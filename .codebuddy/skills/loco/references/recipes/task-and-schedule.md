# 配方：任务与调度

这是智能体最容易搞错的配方，因为三种机制看起来可以互换，实际不能。Loco 完全照搬 Rails 的答案。

| Loco | Rails 对应物 | 触发方式 | 使用场景 |
|---|---|---|---|
| **`Task`** | `rake task` | 人在命令行触发 | 一次性 / 运维工作 |
| **`BackgroundWorker`** | Active Job | 代码在请求中触发 | 请求必须先返回 |
| **Scheduler** | `whenever` / cron | 时钟触发 | 按挂钟时间定期执行 |

**调度器本身不包含工作。** 它的配置里是一个 `run:` 字符串，内容是「任务名加任务参数」，并以子进程执行。因此*周期性工作永远由两部分组成*：执行工作的 `Task`，以及按 cron 表达式运行该任务的调度项——就像 `whenever` 生成调用 `rake` 的 crontab。

如果你正在写调度项，却想在里面塞逻辑，说明你需要的是任务。

## 编写任务

```sh
cargo loco generate task cleanup_sessions
```

```rust
use loco_rs::prelude::*;

pub struct CleanupSessions;

#[async_trait]
impl Task for CleanupSessions {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "cleanup_sessions".to_string(),
            detail: "删除超过保留期的会话".to_string(),
        }
    }

    async fn run(&self, ctx: &AppContext, vars: &task::Vars) -> Result<()> {
        // 可选命令行参数：`cargo loco task cleanup_sessions days:30`
        let days: i64 = vars.cli_arg("days").unwrap_or("30").parse().unwrap_or(30);

        let removed = sessions::Model::purge_older_than(&ctx.db, days).await?;
        tracing::info!(removed, days, "已清理会话");
        Ok(())
    }
}
```

生成器会在 `src/app.rs` 的 `Hooks::register_tasks` 中注册它：

```rust
fn register_tasks(tasks: &mut Tasks) {
    tasks.register(tasks::cleanup_sessions::CleanupSessions);
}
```

运行：

```sh
cargo loco task                              # 列出已注册任务
cargo loco task cleanup_sessions             # 运行
cargo loco task cleanup_sessions days:7      # 带参数运行
```

`vars.cli_arg(key)` 返回 `Result<&str>`——key 缺失时会报错，所以可选参数要用 `.unwrap_or(...)`。

任务名之后的任何内容都会被原样传递，是不是 `key:value` 都行：`cargo loco task import a.csv b.csv --dry-run`。`vars.args()` 会把每个 token 原样作为 `&[String]` 返回（可交给 `clap`，或当作文件列表）。`key:value` 形式的 token **也在** `cli_arg` 中；一个任务应选定一种读取方式并坚持用它。

任务拿到完整的 `AppContext`：`ctx.db`、`ctx.config`、`ctx.storage`、`ctx.mailer`、`ctx.cache`。它在独立进程中运行并退出。

## 设置调度

**调度任务位于 `config/<env>.yaml` 的 `scheduler:` 键下。** 这是调度器默认查找的位置——`Config::scheduler` 是 `Option<scheduler::Config>`。

```yaml
# config/development.yaml
scheduler:
  output: silent
  jobs:
    cleanup_sessions:
      run: "cleanup_sessions days:30"
      schedule: "0 0 3 * * *"
```

也支持独立文件，但必须显式指向它：

```sh
cargo loco generate scheduler                    # 写入 config/scheduler.yaml
cargo loco scheduler --config config/scheduler.yaml --list
```

只写 `config/scheduler.yaml` 然后运行普通 `cargo loco scheduler --list` 会得到 `Scheduler(Empty)`——该文件根本不会被读取。这是最常见的调度错误。

两种方式的 job 块相同：

```yaml
output: silent
jobs:
  cleanup_sessions:
    run: "cleanup_sessions days:30"
    schedule: "0 0 3 * * *"
    tags: ["maintenance"]

  send_digest:
    run: "send_digest"
    schedule: "0 0 8 * * MON"
    output: stdout

  vacuum:
    run: "psql -c 'VACUUM ANALYZE'"
    shell: true
    schedule: "0 30 4 * * SUN"
```

job 字段：

| 字段 | 含义 |
|---|---|
| `run` | 任务名加参数；`shell: true` 时是 shell 命令 |
| `schedule` | cron 表达式，**或普通英语**（见下文） |
| `shell` | 通过 shell 执行而不是调用任务（默认 `false`） |
| `run_on_start` | 调度器启动时也立即运行一次 |
| `tags` | 过滤某个调度进程运行哪些任务 |
| `output` | `silent` 或 `stdout`；覆盖顶层默认值 |

**cron 表达式以秒开头**，不是分钟：`sec min hour day-of-month month day-of-week year`。`0 0 3 * * *` 表示每天 03:00:00。从别处复制的 5 段 crontab 会被误解。

`schedule` 也接受普通英语，Loco 通过 `english-to-cron` 转换——通常更清晰，也完全绕开秒字段陷阱：

```yaml
schedule: "every day at 3:00 am"
schedule: "run every 1 second"
schedule: "at 10:00 am"
```

查看与运行：

```sh
cargo loco scheduler --list                  # 显示解析后的计划
cargo loco scheduler --name cleanup_sessions # 立即运行某个任务
cargo loco scheduler --tag maintenance       # 只运行带指定标签的任务
cargo loco scheduler                         # 启动调度器
```

`cargo loco start` 不会启动调度器。请以独立进程运行（`cargo loco scheduler`），或用 `cargo loco start --all`（服务、worker 与调度器在同一进程）。每次部署只运行一个调度器，否则每个任务会按实例数重复触发。

## 一次选对

- 用户正在等 HTTP 响应 → **worker**（`perform_later`）。
- 人会手动运行 → **task**。
- 必须每晚执行 → **task** + 调度项。
- 必须每晚执行*且很慢* → 仍是 task + 调度项。调度器在独立进程运行它，已经属于请求之外。
- 你正想用 `tokio::spawn` → 你需要的是 **worker**。
