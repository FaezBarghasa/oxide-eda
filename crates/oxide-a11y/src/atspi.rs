//! Linux AT-SPI2 D-Bus bridge adapter (`org.a11y.atspi.*`).
//!
//! Reads `AT_SPI_BUS_ADDRESS` and degrades to a graceful no-op in headless CI
//! environments where no accessibility bus is running.

use crate::{A11yBackend, A11yTreeSnapshot};

/// AT-SPI2 D-Bus bridge state holding the latest validated snapshot.
/// Note: actual D-Bus `org.a11y.atspi.*` object export requires a live bus
/// transport (`zbus`/AccessKit); `connected` remains `false` until wired so
/// callers never mistake in-memory validation for live OS accessibility.
#[derive(Debug, Default)]
pub struct AtspiBridge {
    bus_address: Option<String>,
    enabled: bool,
    connected: bool,
    last_snapshot: Option<A11yTreeSnapshot>,
    publish_count: u64,
}

impl AtspiBridge {
    /// Detect `AT_SPI_BUS_ADDRESS` from the current environment.
    pub fn from_env() -> Self {
        let bus_address = std::env::var("AT_SPI_BUS_ADDRESS")
            .ok()
            .filter(|s| !s.trim().is_empty());
        let enabled = bus_address.is_some();
        Self {
            bus_address,
            enabled,
            connected: false,
            last_snapshot: None,
            publish_count: 0,
        }
    }

    pub fn is_dbus_connected(&self) -> bool {
        self.connected
    }

    pub fn bus_address(&self) -> Option<&str> {
        self.bus_address.as_deref()
    }

    pub fn last_snapshot(&self) -> Option<&A11yTreeSnapshot> {
        self.last_snapshot.as_ref()
    }

    pub fn publish_count(&self) -> u64 {
        self.publish_count
    }

    /// Format the current root object path for `org.a11y.atspi.Accessible`.
    pub fn object_path(node_id: u64) -> String {
        format!("/org/a11y/atspi/accessible/{node_id}")
    }
}

impl A11yBackend for AtspiBridge {
    fn backend_name(&self) -> &'static str {
        "linux-atspi2"
    }

    fn is_active(&self) -> bool {
        self.enabled && self.connected
    }

    fn publish(&mut self, snapshot: &A11yTreeSnapshot) -> Result<(), String> {
        snapshot.validate().map_err(|e| e.to_string())?;
        self.last_snapshot = Some(snapshot.clone());
        if !self.connected {
            return Err("AT-SPI2 D-Bus transport is not connected".to_string());
        }
        self.publish_count += 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build_ide_snapshot;

    #[test]
    fn atspi_bridge_reports_inactive_without_dbus_connection() {
        let mut bridge = AtspiBridge::default();
        assert_eq!(bridge.backend_name(), "linux-atspi2");
        assert!(!bridge.is_active());
        assert!(!bridge.is_dbus_connected());
        assert_eq!(
            AtspiBridge::object_path(40),
            "/org/a11y/atspi/accessible/40"
        );
        let snap = build_ide_snapshot(1, "Board.oxpcb", &["File"], &["Board.oxpcb"], "Ready");
        let err = bridge
            .publish(&snap)
            .expect_err("publish must fail honestly when D-Bus is disconnected");
        assert!(err.contains("not connected"));
        assert_eq!(bridge.publish_count(), 0);
        assert!(bridge.last_snapshot().is_some());
    }
}
