use sysinfo::System;

/// Sorting strategy for processes
#[derive(Debug, Clone, Copy)]
pub enum SortBy {
    Memory,
    Cpu,
}

/// Represents information about a single process
#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu_usage: f32,
    pub memory_mb: u64,
}

/// Represents a collection of process information
pub struct ProcessList {
    pub processes: Vec<ProcessInfo>,
}

impl ProcessList {
    /// Gather information about all running processes
    pub fn gather(limit: usize, sort_by: SortBy) -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();
        
        // Small delay to allow accurate CPU measurement
        std::thread::sleep(std::time::Duration::from_millis(100));
        sys.refresh_all();

        let mut processes: Vec<ProcessInfo> = sys
            .processes()
            .iter()
            .map(|(pid, process)| ProcessInfo {
                pid: pid.as_u32(),
                name: process.name().to_string(),
                cpu_usage: process.cpu_usage(),
                memory_mb: process.memory() / 1024,
            })
            .collect();

        // Sort based on the specified strategy
        match sort_by {
            SortBy::Memory => processes.sort_by(|a, b| b.memory_mb.cmp(&a.memory_mb)),
            SortBy::Cpu => processes.sort_by(|a, b| b.cpu_usage.partial_cmp(&a.cpu_usage).unwrap_or(std::cmp::Ordering::Equal)),
        }
        
        processes.truncate(limit);

        ProcessList { processes }
    }

    /// Get total memory used by tracked processes
    pub fn total_memory_mb(&self) -> u64 {
        self.processes.iter().map(|p| p.memory_mb).sum()
    }

    /// Get average CPU usage across tracked processes
    pub fn average_cpu_usage(&self) -> f32 {
        if self.processes.is_empty() {
            0.0
        } else {
            self.processes.iter().map(|p| p.cpu_usage).sum::<f32>() / self.processes.len() as f32
        }
    }
}
