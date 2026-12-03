---
description: Rust 与 TypeScript 代码的注释、命名、结构规范；编写或修改任何源码时参考
alwaysApply: true
enabled: true
---

# 代码风格

- 所有新增与修改的代码写**中文注释**：公共项、模块用 `///`；关键步骤用 `//` 说明「为什么」；Vue 页面用注释说明职责。避免逐行翻译代码本身。
- 函数名、类型名、变量名、文件名、命令保持英文；注释、错误消息、文档用中文。
- Loco：先 `cargo loco generate` 再编辑；胖模型、瘦控制器；禁止手改 `src/models/_entities/`；处理器里不出现 `.unwrap()`、`tokio::spawn`、`std::env::var`。
- 保持函数短小内聚，避免预设仓库层或包装器；优先清晰的领域命名。
- 测试聚焦应用行为，不用一次性脚本代替测试。
- 完成前运行 `cargo fmt --all`、`cargo clippy --all-targets -- -D warnings`、`cargo test`；前端运行 `vp check`、`vp build`。
