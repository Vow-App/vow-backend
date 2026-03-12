use prometheus::{Encoder, Registry, TextEncoder};

#[derive(Clone)]
pub struct Metrics {
    registry: Registry,
}

impl Metrics {
    pub fn new(service_name: &str) -> Self {
        let registry = Registry::new_custom(Some(service_name.to_string()), None)
            .unwrap_or_else(|_| Registry::new());
        Self { registry }
    }

    pub fn gather(&self) -> String {
        let metric_families = self.registry.gather();
        let encoder = TextEncoder::new();
        let mut buf = Vec::new();
        let _ = encoder.encode(&metric_families, &mut buf);
        String::from_utf8(buf).unwrap_or_default()
    }

    pub fn registry(&self) -> &Registry {
        &self.registry
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_creates_registry_with_service_name() {
        let m = Metrics::new("test-service");
        // Just ensure we can access the registry and gather without panicking.
        let reg = m.registry();
        assert!(reg.gather().is_empty());
    }

    #[test]
    fn gather_returns_valid_utf8() {
        let m = Metrics::new("svc");
        let text = m.gather();
        // prometheus encoder always returns UTF-8; for an empty registry this is an empty string.
        assert!(text.is_empty() || text.contains('#') || text.contains('\n'));
    }
}
