use std::net::TcpListener;
use std::sync::Once;

use sqlx::PgPool;
use zero2prod::configuration::get_configuration;

fn init_test_tracing() {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        let filter = tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));

        tracing_subscriber::fmt()
            .with_env_filter(filter)
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::CLOSE)
            .init();
    });
}

/// 启动一个跑在随机端口上的服务实例，测试结束随进程退出一起回收。
pub struct TestApp {
    pub address: String,
}

impl TestApp {
    pub fn spawn() -> Self {
        let configuration = get_configuration().expect("Failed to read configuration");
        let database = PgPool::connect_lazy(&configuration.database.connection_string())
            .expect("Invalid database configuration");
        Self::spawn_with_database(database)
    }

    pub fn spawn_with_database(database: PgPool) -> Self {
        init_test_tracing();
        let listener = TcpListener::bind("127.0.0.1:0").expect("Failed to bind random port");
        let port = listener.local_addr().unwrap().port();
        tracing::debug!(port, "启动集成测试服务");
        let server = zero2prod::startup::run(listener, database).expect("Failed to bind address");

        // 服务跑在独立线程里的 actix System 上，不受测试自身 runtime 影响
        std::thread::spawn(move || {
            let system = actix_web::rt::System::new();
            system.block_on(server).expect("Server did not run");
        });

        TestApp {
            address: format!("http://127.0.0.1:{}", port),
        }
    }

    /// 拼接完整 URL，例如 `app.url("/health_check")`
    pub fn url(&self, path: &str) -> String {
        format!("{}{}", self.address, path)
    }
}

/// 按需逐条调用，避免 `cargo test` 对每个用例都报 unused 警告
#[allow(dead_code)]
pub async fn send_get(url: &str) -> reqwest::Response {
    reqwest::Client::new()
        .get(url)
        .send()
        .await
        .expect("Failed to execute request")
}

/// 用 serde 序列化 body 并发 POST，同时自动带上 `Content-Type: application/json`
#[allow(dead_code)]
pub async fn send_post_json<T: serde::Serialize>(url: &str, body: &T) -> reqwest::Response {
    reqwest::Client::new()
        .post(url)
        .json(body)
        .send()
        .await
        .expect("Failed to execute request")
}

/// 原样发送字符串 body（用于测试非法 JSON、缺失 Content-Type 等场景）
#[allow(dead_code)]
pub async fn send_post_raw(
    url: &str,
    content_type: Option<&str>,
    body: &'static str,
) -> reqwest::Response {
    let mut request = reqwest::Client::new().post(url).body(body);
    if let Some(content_type) = content_type {
        request = request.header("Content-Type", content_type);
    }
    request.send().await.expect("Failed to execute request")
}

#[allow(dead_code)]
pub fn assert_status(response: &reqwest::Response, expected: u16) {
    assert_eq!(
        response.status().as_u16(),
        expected,
        "unexpected status: {:?}",
        response
    );
}
