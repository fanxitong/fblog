use loco_rs::prelude::*;

use crate::views::home::HomeResponse;

#[debug_handler]
async fn current() -> Result<Response> {
    format::json(HomeResponse::new("loco"))
}

pub fn routes() -> Routes {
    // app.rs 已统一加 /api 前缀，这里只挂根路径。
    Routes::new().add("/", get(current))
}
