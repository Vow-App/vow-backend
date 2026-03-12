use opentelemetry::global;
use opentelemetry_otlp::WithExportConfig;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

pub fn init_tracing(
    service_name: &str,
    otel_exporter_url: Option<&str>,
    rust_log: Option<&str>,
) -> anyhow::Result<()> {
    let filter = tracing_subscriber::EnvFilter::try_new(rust_log.unwrap_or("info"))
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));

    let fmt_layer = tracing_subscriber::fmt::layer().json();

    if let Some(url) = otel_exporter_url {
        let exporter = opentelemetry_otlp::new_exporter().http().with_endpoint(url);
        let tracer = opentelemetry_otlp::new_pipeline()
            .tracing()
            .with_exporter(exporter)
            .with_trace_config(opentelemetry_sdk::trace::Config::default().with_resource(
                opentelemetry_sdk::Resource::new(vec![opentelemetry::KeyValue::new(
                    "service.name",
                    service_name.to_string(),
                )]),
            ))
            .install_batch(opentelemetry_sdk::runtime::Tokio)?;

        let otel_layer = tracing_opentelemetry::layer().with_tracer(tracer);

        tracing_subscriber::registry()
            .with(filter)
            .with(fmt_layer)
            .with(otel_layer)
            .init();
    } else {
        tracing_subscriber::registry()
            .with(filter)
            .with(fmt_layer)
            .init();
    }

    Ok(())
}

pub fn shutdown_tracing() {
    global::shutdown_tracer_provider();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_tracing_without_otel_exporter_url_ok() {
        let res = init_tracing("svc", None, Some("info"));
        assert!(res.is_ok());
        shutdown_tracing();
    }

    // OTEL exporter path is exercised indirectly in integration environments where a Tokio
    // runtime is available. In unit tests we only validate the non-OTEL branch to avoid
    // requiring a global runtime in-process.
}
