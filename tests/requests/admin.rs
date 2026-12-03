//! 管理端接口的认证测试。

use fblog::app::App;
use loco_rs::testing::prelude::*;
use serial_test::serial;

#[tokio::test]
#[serial]
async fn admin_requires_jwt() {
    request::<App, _, _>(|request, _ctx| async move {
        // 未携带 JWT 时，extractor 在处理器执行前就拒绝请求。
        let response = request.get("/api/admin/posts").await;
        assert_eq!(response.status_code(), 401);
    })
    .await;
}
