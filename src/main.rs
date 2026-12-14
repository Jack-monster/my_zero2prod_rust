use std::net::TcpListener;

use zero2prod::{configuration::get_configuration, startup::run};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let settings = get_configuration()?;
    let listener = TcpListener::bind((
        settings.application_host.as_str(),
        settings.application_port,
    ))?;
    run(listener)?.await?;
    Ok(())
}
