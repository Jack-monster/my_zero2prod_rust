use std::net::TcpListener;

use sqlx::PgPool;
use zero2prod::{configuration::get_configuration, startup::run};
use zero2prod::telemetry::init_telemetry;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _guard = init_telemetry();
    tracing::info!("正在启动zero2prod!");
    tracing::debug!("调试日志已开启");

    let settings = get_configuration()?;
    let database = PgPool::connect(&settings.database.connection_string()).await?;
    let listener = TcpListener::bind((
        settings.application_host.as_str(),
        settings.application_port,
    ))?;
    run(listener, database)?.await?;
    Ok(())
}
