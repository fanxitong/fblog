//! 管理端接口：登录、文章 CRUD、发布同步、导出导入与预渲染。
//!
//! 除 login 外，所有处理器都带 `auth::JWT` extractor，未登录请求会在进入
//! handler 之前被 401 拒绝。

use axum_extra::extract::cookie::{Cookie, SameSite};
use loco_rs::prelude::*;

use crate::{
    dtos::posts::{ImportRequest, LoginRequest, PostWriteRequest},
    models::posts,
    services::{content_io, prerender, publish},
    settings::Settings,
};

/// 管理员登录：校验配置里的密码哈希，签发写入 HttpOnly Cookie 的 JWT。
#[debug_handler]
async fn login(State(ctx): State<AppContext>, Json(input): Json<LoginRequest>) -> Result<Response> {
    let settings = Settings::from_context(&ctx)?;
    if settings.admin.password_hash.is_empty()
        || !loco_rs::hash::verify_password(&input.password, &settings.admin.password_hash)
    {
        return Err(loco_rs::Error::Unauthorized("密码错误".to_string()));
    }

    let jwt = ctx.config.get_jwt_config()?;
    let token = loco_rs::auth::jwt::JWT::new(&jwt.secret)
        .generate_token(jwt.expiration, "admin".to_string(), serde_json::Map::new())
        .map_err(|error| loco_rs::Error::Message(error.to_string()))?;

    let secure = settings.site.base_url.starts_with("https://");
    let cookie = Cookie::build(("fblog_admin", token))
        .path("/")
        .http_only(true)
        .secure(secure)
        .same_site(SameSite::Lax)
        .build();

    format::render()
        .cookies(&[cookie])?
        .json(serde_json::json!({"ok": true}))
}

/// 登出：清空 JWT Cookie。
#[debug_handler]
async fn logout() -> Result<Response> {
    let mut cookie = Cookie::new("fblog_admin", "");
    cookie.make_removal();
    cookie.set_path("/");
    format::render()
        .cookies(&[cookie])?
        .json(serde_json::json!({"ok": true}))
}

/// 后台文章列表：包含草稿与同步状态。
#[debug_handler]
async fn list(_auth: auth::JWT, State(ctx): State<AppContext>) -> Result<Response> {
    let found = posts::Model::all_for_admin(&ctx.db).await?;
    let mut items = Vec::new();
    for post in &found {
        items.push(post.to_admin_post(&ctx.db).await?);
    }
    format::json(items)
}

/// 新建或更新文章。
#[debug_handler]
async fn save(
    _auth: auth::JWT,
    State(ctx): State<AppContext>,
    Json(input): Json<PostWriteRequest>,
) -> Result<Response> {
    let post = posts::ActiveModel::save_from_input(&ctx.db, &input).await?;
    format::json(post.to_admin_post(&ctx.db).await?)
}

/// 删除文章。
#[debug_handler]
async fn destroy(
    _auth: auth::JWT,
    Path(slug): Path<String>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let post = posts::Model::find_by_slug(&ctx.db, &slug).await?;
    posts::Entity::delete_by_id(post.id).exec(&ctx.db).await?;
    format::json(serde_json::json!({"ok": true}))
}

/// 发布并同步到博客园。
#[debug_handler]
async fn publish_post(
    _auth: auth::JWT,
    Path(slug): Path<String>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    publish::publish_and_sync(&ctx, &slug, false).await?;
    format::json(serde_json::json!({"ok": true}))
}

/// 导出一篇文章为 `contents/<slug>.md`。
#[debug_handler]
async fn export_post(
    _auth: auth::JWT,
    Path(slug): Path<String>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let settings = Settings::from_context(&ctx)?;
    let post = posts::Model::find_by_slug(&ctx.db, &slug).await?;
    let path = content_io::export_post(&ctx.db, &post, std::path::Path::new("contents")).await?;
    let _ = settings;
    format::json(serde_json::json!({"ok": true, "path": path.to_string_lossy()}))
}

/// 从 `contents/` 导入全部 md 文件。
#[debug_handler]
async fn import_posts(
    _auth: auth::JWT,
    State(ctx): State<AppContext>,
    Json(input): Json<ImportRequest>,
) -> Result<Response> {
    let summary = content_io::import_dir(
        &ctx.db,
        std::path::Path::new("contents"),
        input.overwrite_sync,
    )
    .await?;
    format::json(serde_json::json!({
        "created": summary.created,
        "updated": summary.updated,
        "failed": summary.failed,
    }))
}

/// 重新生成全部静态页。
#[debug_handler]
async fn prerender_all(_auth: auth::JWT, State(ctx): State<AppContext>) -> Result<Response> {
    let settings = Settings::from_context(&ctx)?;
    let count = prerender::write_all(&ctx.db, &settings).await?;
    format::json(serde_json::json!({"ok": true, "count": count}))
}

/// 登记管理端路由。
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/admin")
        .add("/login", post(login))
        .add("/logout", post(logout))
        .add("/posts", get(list))
        .add("/posts", post(save))
        .add("/posts/{slug}", delete(destroy))
        .add("/posts/{slug}/publish", post(publish_post))
        .add("/posts/{slug}/export", post(export_post))
        .add("/posts/{slug}/prerender", post(prerender_all))
        .add("/import", post(import_posts))
}
