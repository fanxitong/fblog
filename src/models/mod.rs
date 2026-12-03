//! 领域模型：实体由生成器维护，领域逻辑写在同名模型文件中。

pub mod _entities;

// inject-above：生成器在此插入新模型的模块声明。
pub mod post_tags;
pub mod posts;
pub mod tags;
