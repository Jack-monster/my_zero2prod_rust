mod common;

use sqlx::{Connection, PgConnection};
use common::{TestApp, assert_status, send_post_json, send_post_raw};
use zero2prod::configuration::get_configuration;
use zero2prod::routes::Subscription;

fn valid_subscription() -> Subscription {
    Subscription {
        name: "Jack".into(),
        email: "jack@example.com".into(),
    }
}

#[tokio::test]
async fn subscribe_returns_200_for_valid_form_data() {
    let app = TestApp::spawn();
    let configuration = get_configuration().expect("Failed to read configuration");
    let connect_string = configuration.database.connection_string();
    let _connection = PgConnection::connect(&connect_string).await.expect("Failed to connect to Postgres");

    let response = send_post_json(&app.url("/subscriptions"), &valid_subscription()).await;

    assert_status(&response, 200);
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
