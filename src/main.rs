mod system_info;
mod process_info;
mod monitor;

use monitor::Monitor;
use process_info::SortBy;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "Process Monitor")]
#[command(about = "A system and process monitor", long_about = None)]
struct Args {
    /// Number of top processes to display (default: 10)
    #[arg(short, long, default_value = "10")]
    limit: usize,

    /// Sort processes by 'memory' or 'cpu' (default: memory)
    #[arg(short, long, default_value = "memory")]
    sort: String,
}

fn main() {
    let args = Args::parse();

    // Parse sort option
    let sort_by = match args.sort.to_lowercase().as_str() {
        "cpu" => SortBy::Cpu,
        "memory" => SortBy::Memory,
        _ => {
            eprintln!("Invalid sort option: {}. Use 'memory' or 'cpu'", args.sort);
            std::process::exit(1);
        }
    };

    // Create a monitor with specified options
    let monitor = Monitor::new(args.limit, sort_by);

    // Display system information
    monitor.display_system_info();

    // Display process information
    monitor.display_process_info();
}
