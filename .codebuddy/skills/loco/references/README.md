# Loco 参考资料说明

本目录保存与 `Cargo.toml` 中 `loco-rs` 版本匹配的框架资料，供按需查阅。

- `starter-app.md`、`workflow.md`、`errors.md`、`doctrine.md`、`recipes/` 是面向人的指南，叙述性内容已全部译为中文；代码示例中的 API 符号、命令行参数和路径保留原文。
- `api-index.md`、`sea-orm-index.md` 是从 rustdoc 自动生成的**完整公开 API 清单**。符号名、方法签名必须保持原文，翻译会破坏其可用性，因此保留原样；需要确认某个 API 是否存在时直接搜索这两个文件。

规则：不要凭记忆猜测 `loco_rs` 的符号名；先在这里搜索，再打开框架源码。
