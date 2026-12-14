use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{fmt, EnvFilter, Layer};
use tracing_subscriber::fmt::format::FmtSpan;
use tracing_subscriber::prelude::__tracing_subscriber_SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

pub fn init_telemetry() -> WorkerGuard {
    let console = fmt::layer()
        .pretty()
        .fmt_fields(fmt::format::debug_fn(|writer, field, value| {
            match field.name() {
                "http.method" | "http.route" => {
                    write!(writer, "{value:?} ")
                }

                "http.status_code" => {
                    write!(writer, "status={value:?}")
                }

                "request_id" => {
                    write!(writer, "id={value:?}")
                }

                name if name.starts_with("http.")
                    || name.starts_with("otel.") =>
                    {
                        Ok(())
                    }

                name => {
                    write!(writer, "{name}={value:?} ")
                }
            }
        }))
        .with_ansi(true)
        .with_target(false)
        .with_file(false)
        .with_line_number(false)
        .with_span_events(FmtSpan::CLOSE)
        .with_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info")),
        );
    let appender = tracing_appender::rolling::daily("logs", "app.jsonl");
    let (writer, guard) = tracing_appender::non_blocking(appender);
    let file = fmt::layer()
        .json()
        .with_writer(writer)
        .with_span_events(FmtSpan::CLOSE)
        .with_filter(EnvFilter::new("info,zero2prod=debug"));

    tracing_subscriber::registry()
        .with(console)
        .with(file)
        // SQLx 检查日志级别后可能留下旧的过滤结果，强制每次重新判断。
        // https://github.com/tokio-rs/tracing/issues/2519
        .with(tracing_subscriber::filter::dynamic_filter_fn(|_, _| true))
        .init();
    guard
}
