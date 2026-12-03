//! 站点信息接口。

use loco_rs::prelude::*;

use crate::{dtos::posts::SiteInfo, settings::Settings};

/// 返回站点标题、描述与 base_url，前端首次加载时填充页面元信息。
#[debug_handler]
async fn index(State(ctx): State<AppContext>) -> Result<Response> {
    let settings = Settings::from_context(&ctx)?;
    format::json(SiteInfo {
        title: settings.site.title,
        description: settings.site.description,
        base_url: settings.site.base_url,
    })
}

/// 登记站点路由。
pub fn routes() -> Routes {
    Routes::new().prefix("/site").add("/", get(index))
}
