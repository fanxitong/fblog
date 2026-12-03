//! 应用自定义配置。
//!
//! Loco 要求所有设置都来自 `config/<env>.yaml` 的 `settings:` 块，
//! 业务代码里不允许直接读环境变量。这里一次性反序列化成类型化结构。

use loco_rs::prelude::*;
use serde::Deserialize;

/// 全部自定义设置的根结构。
#[derive(Debug, Clone, Deserialize)]
pub struct Settings {
    /// 站点信息。
    pub site: SiteSettings,
    /// 内容（导入导出）设置。
    #[serde(default)]
    pub content: ContentSettings,
    /// 单管理员设置。
    pub admin: AdminSettings,
    /// 博客园同步设置。
    #[serde(default)]
    pub cnblogs: CnblogsSettings,
}

/// 站点展示信息。
#[derive(Debug, Clone, Deserialize)]
pub struct SiteSettings {
    pub title: String,
    pub description: String,
    pub base_url: String,
}

/// 内容相关设置。
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ContentSettings {
    /// 发布成功后是否立刻导出 md 到 `contents/`。
    #[serde(default)]
    pub auto_export: bool,
}

/// 单管理员认证设置。密码哈希由 `cargo loco task hash-password` 生成。
#[derive(Debug, Clone, Deserialize)]
pub struct AdminSettings {
    pub password_hash: String,
}

/// 博客园 MetaWeblog 设置。默认关闭，避免本地开发误触发外部发布。
#[derive(Debug, Clone, Default, Deserialize)]
pub struct CnblogsSettings {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub endpoint: String,
    #[serde(default)]
    pub blog_id: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub token: String,
}

impl Settings {
    /// 从 `AppContext` 读取并反序列化设置；配置缺失或字段类型错误时启动报错。
    pub fn from_context(ctx: &AppContext) -> Result<Self> {
        ctx.config.settings::<Self>()
    }
}
