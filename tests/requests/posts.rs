//! 公开文章接口的请求测试。

use fblog::app::App;
use loco_rs::testing::prelude::*;
use serial_test::serial;

#[tokio::test]
#[serial]
async fn site_and_posts_are_public() {
    request::<App, _, _>(|request, _ctx| async move {
        let site = request.get("/api/site").await;
        assert_eq!(site.status_code(), 200);

        let posts = request.get("/api/posts").await;
        assert_eq!(posts.status_code(), 200);
        posts.assert_json(&serde_json::json!({
            "items": [],
            "page": 1,
            "per_page": 10,
            "total": 0,
        }));

        let missing = request.get("/api/posts/not-exists").await;
        assert_eq!(missing.status_code(), 404);
    })
    .await;
}
