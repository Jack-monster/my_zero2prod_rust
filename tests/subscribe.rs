mod common;

use common::{TestApp, assert_status, send_post_json, send_post_raw};
use sqlx::PgPool;
use zero2prod::routes::Subscription;

fn valid_subscription() -> Subscription {
    Subscription {
        name: "Jack".into(),
        email: "jack@example.com".into(),
    }
}

// sqlx:test 会读取.env 以及migration 中的迁移脚本， 创建一个测试数据库 并提供连接池
// 测试成功则会删除这个数据库 ,失败会保留进行排查
#[sqlx::test]
async fn subscribe_returns_200_for_valid_form_data(database: PgPool) {
    let app = TestApp::spawn_with_database(database.clone());
    let subscription = valid_subscription();
    let response = send_post_json(&app.url("/subscriptions"), &subscription).await;
    assert_status(&response, 200);

    let saved = sqlx::query!(
        "SELECT email, name FROM subscription WHERE email = $1",
        subscription.email,
    )
    .fetch_one(&database)
    .await
    .expect("Failed to fetch saved subscription");
    assert_eq!(saved.name, subscription.name);
    assert_eq!(saved.email, subscription.email);
}

#[tokio::test]
async fn subscribe_returns_400_when_data_is_missing() {
    let app = TestApp::spawn();

    assert_status(
        &send_post_raw(
            &app.url("/subscriptions"),
            Some("application/json"),
            r#"{"name":"Jack"}"#,
        )
        .await,
        400,
    );
    assert_status(
        &send_post_raw(
            &app.url("/subscriptions"),
            Some("application/json"),
            r#"{"email":"jack@example.com"}"#,
        )
        .await,
        400,
    );
}

#[tokio::test]
async fn subscribe_returns_400_when_body_is_not_valid_json() {
    let app = TestApp::spawn();

    let response = send_post_raw(
        &app.url("/subscriptions"),
        Some("application/json"),
        r#"{"name": "Jack", "email": "jack@example.com""#,
    )
    .await;

    assert_status(&response, 400);
}

#[tokio::test]
async fn subscribe_returns_400_when_field_has_wrong_type() {
    let app = TestApp::spawn();

    let response = send_post_raw(
        &app.url("/subscriptions"),
        Some("application/json"),
        r#"{"name":"Jack","email":42}"#,
    )
    .await;

    assert_status(&response, 400);
}

// 缺少 Content-Type 时 actix 的 Json 提取器返回 415（Unsupported Media Type）
#[tokio::test]
async fn subscribe_returns_415_when_content_type_is_not_json() {
    let app = TestApp::spawn();

    let response = send_post_raw(
        &app.url("/subscriptions"),
        None,
        r#"{"name":"Jack","email":"jack@example.com"}"#,
    )
    .await;

    assert_status(&response, 415);
}
