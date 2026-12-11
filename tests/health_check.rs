mod common;

use common::{TestApp, assert_status, send_get};

#[tokio::test]
async fn health_check_works() {
    // Arrange 编排环境
    let app = TestApp::spawn();

    // Act 进行测试行为并拿到结果
    let response = send_get(&app.url("/health_check")).await;

    // Assert 测试结果
    assert_status(&response, 200);
    assert_eq!(response.content_length(), Some(0));
}
