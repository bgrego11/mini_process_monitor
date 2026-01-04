use sysinfo::System;
use std::time::Duration;

/// Represents system-level information
pub struct SystemInfo {
    pub total_memory_mb: u64,
    pub used_memory_mb: u64,
    pub cpu_count: usize,
    pub uptime_secs: u64,
}

impl SystemInfo {
    /// Gather current system information
    pub fn gather() -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();

        let total_memory_mb = sys.total_memory() / 1024;
        let used_memory_mb = sys.used_memory() / 1024;
        let cpu_count = sys.cpus().len();
        let uptime_secs = System::uptime();

        SystemInfo {
            total_memory_mb,
            used_memory_mb,
            cpu_count,
            uptime_secs,
        }
    }

    /// Calculate memory usage percentage
    pub fn memory_usage_percent(&self) -> f64 {
        if self.total_memory_mb == 0 {
            0.0
        } else {
            (self.used_memory_mb as f64 / self.total_memory_mb as f64) * 100.0
        }
    }

    /// Format uptime as human-readable string
    pub fn uptime_string(&self) -> String {
        let duration = Duration::from_secs(self.uptime_secs);
        let days = duration.as_secs() / 86400;
        let hours = (duration.as_secs() % 86400) / 3600;
        let minutes = (duration.as_secs() % 3600) / 60;

        format!("{}d {}h {}m", days, hours, minutes)
    }
}
