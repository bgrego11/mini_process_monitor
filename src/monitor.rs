use crate::system_info::SystemInfo;
use crate::process_info::{ProcessList, SortBy};

/// Main monitor that coordinates data gathering and presentation
pub struct Monitor {
    pub system_info: SystemInfo,
    pub process_list: ProcessList,
    pub sort_by: SortBy,
}

impl Monitor {
    /// Create a new monitor and gather current system and process data
    pub fn new(process_limit: usize, sort_by: SortBy) -> Self {
        let system_info = SystemInfo::gather();
        let process_list = ProcessList::gather(process_limit, sort_by);

        Monitor {
            system_info,
            process_list,
            sort_by,
        }
    }

    /// Display system-level information
    pub fn display_system_info(&self) {
        println!("╔════════════════════════════════════════╗");
        println!("║         SYSTEM INFORMATION             ║");
        println!("╚════════════════════════════════════════╝");
        println!("Total Memory:     {} MB", self.system_info.total_memory_mb);
        println!("Used Memory:      {} MB", self.system_info.used_memory_mb);
        println!("Memory Usage:     {:.2}%", self.system_info.memory_usage_percent());
        println!("CPU Count:        {}", self.system_info.cpu_count);
        println!("System Uptime:    {}", self.system_info.uptime_string());
        println!();
    }

    /// Display process-level information
    pub fn display_process_info(&self) {
        let sort_label = match self.sort_by {
            SortBy::Memory => "MEMORY",
            SortBy::Cpu => "CPU USAGE",
        };

        println!("╔════════════════════════════════════════════════════════════════════════════╗");
        println!("║                  TOP PROCESSES BY {}                     ║", format!("{:<14}", sort_label));
        println!("╠═════════╦═══════════════════════════╦═════════════╦════════════════════════╣");
        println!("║   PID   ║       Process Name        ║  Memory MB  ║    CPU Usage %         ║");
        println!("╠═════════╬═══════════════════════════╬═════════════╬════════════════════════╣");

        for process in &self.process_list.processes {
            println!(
                "║ {:7} ║ {:25} ║ {:11} ║ {:20.2}         ║",
                process.pid,
                truncate_string(&process.name, 25),
                process.memory_mb,
                process.cpu_usage
            );
        }

        println!("╚═════════╩═══════════════════════════╩═════════════╩════════════════════════╝");
        println!("Average CPU Usage (tracked): {:.2}%", self.process_list.average_cpu_usage());
        println!("Total Memory (tracked):      {} MB", self.process_list.total_memory_mb());
        println!();
    }
}

/// Helper function to truncate strings to a maximum length
fn truncate_string(s: &str, max_len: usize) -> String {
    if s.len() > max_len {
        format!("{}...", &s[..max_len - 3])
    } else {
        s.to_string()
    }
}
