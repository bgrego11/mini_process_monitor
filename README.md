# Process Monitor

A lightweight, command-line system and process monitoring utility written in Rust. Displays real-time system metrics and tracks resource consumption by individual processes with flexible sorting and filtering options.

## Features

### System-Level Metrics
- **Total Memory**: Available system RAM
- **Used Memory**: Currently allocated memory
- **Memory Usage %**: Percentage of total memory in use
- **CPU Count**: Number of logical CPU cores
- **System Uptime**: Time since last boot (formatted as days/hours/minutes)

### Process-Level Metrics
- **PID**: Process identifier
- **Process Name**: Executable name
- **Memory Usage**: Memory consumption in MB
- **CPU Usage %**: Current CPU utilization percentage
- **Flexible Sorting**: Sort by memory or CPU usage
- **Configurable Limits**: Display top N processes (default: 10)

## Building

### Prerequisites
- Rust 1.70+ (install from [rustup.rs](https://rustup.rs))

### Build Instructions

```bash
# Clone or navigate to the project directory
cd mini_process_monitor

# Build release binary (optimized)
cargo build --release

# Binary location
./target/release/mini_process_monitor
```

## Usage

### Basic Usage
Display top 10 processes by memory usage (default):
```bash
./target/release/mini_process_monitor
```

### Command-Line Arguments

#### `--sort` / `-s`
Choose sorting metric:
```bash
# Sort by memory (default)
./target/release/mini_process_monitor --sort memory

# Sort by CPU usage
./target/release/mini_process_monitor --sort cpu
```

#### `--limit` / `-l`
Display top N processes:
```bash
# Show top 5 processes
./target/release/mini_process_monitor --limit 5

# Show top 20 processes
./target/release/mini_process_monitor --limit 20
```

### Combined Examples

```bash
# Top 5 processes by CPU usage
./target/release/mini_process_monitor --sort cpu --limit 5

# Short form (same result)
./target/release/mini_process_monitor -s cpu -l 5

# Top 15 processes by memory
./target/release/mini_process_monitor -l 15

# View help
./target/release/mini_process_monitor --help
```

## Example Output

```
╔════════════════════════════════════════╗
║         SYSTEM INFORMATION             ║
╚════════════════════════════════════════╝
Total Memory:     16777216 MB
Used Memory:      12349344 MB
Memory Usage:     73.61%
CPU Count:        8
System Uptime:    22d 16h 1m

╔════════════════════════════════════════════════════════════════════════════╗
║                  TOP PROCESSES BY CPU USAGE                               ║
╠═════════╦═══════════════════════════╦═════════════╦════════════════════════╣
║   PID   ║       Process Name        ║  Memory MB  ║    CPU Usage %         ║
╠═════════╬═══════════════════════════╬═════════════╬════════════════════════╣
║   23488 ║ mini_process_monitor      ║        5664 ║                 0.36   ║
║   56935 ║ Code Helper (Renderer)    ║      497504 ║                 0.11   ║
║    3679 ║ Code Helper (GPU)         ║       72992 ║                 0.09   ║
║    3648 ║ Google Chrome Helper (... ║       58048 ║                 0.08   ║
║     906 ║ Google Chrome Helper      ║       63776 ║                 0.04   ║
╚═════════╩═══════════════════════════╩═════════════╩════════════════════════╝
Average CPU Usage (tracked): 0.14%
Total Memory (tracked):      697984 MB
```

## Architecture

### Project Structure

```
src/
├── main.rs           # CLI argument parsing and entry point
├── system_info.rs    # System-level metric collection
├── process_info.rs   # Process-level metric collection and sorting
└── monitor.rs        # Data coordination and display formatting
```

### Design Patterns

#### **Modular Architecture**
Each responsibility has its own module for clarity and maintainability:
- **system_info**: Handles system resource queries
- **process_info**: Manages process data and sorting strategies
- **monitor**: Coordinates data gathering and presentation
- **main**: CLI interface and argument handling

#### **Data Flow**
```
main.rs (CLI args)
    ↓
monitor.rs (coordinate)
    ├→ system_info.rs (gather metrics)
    └→ process_info.rs (gather & sort processes)
    ↓
Display formatted output
```

#### **Sorting Strategy Pattern**
The `SortBy` enum allows flexible sorting without hardcoding:
```rust
pub enum SortBy {
    Memory,
    Cpu,
}
```

This makes it easy to add new sorting metrics in the future.

### Key Implementation Details

#### CPU Usage Measurement
The sysinfo crate requires two system snapshots to calculate CPU usage (measures the delta between samples):
```rust
sys.refresh_all();
std::thread::sleep(std::time::Duration::from_millis(100));
sys.refresh_all();  // Second refresh captures the delta
```

#### Iterator Chaining
Process data transformation uses Rust's idiomatic iterator pattern:
```rust
let processes: Vec<ProcessInfo> = sys
    .processes()
    .iter()
    .map(|(pid, process)| ProcessInfo { /* ... */ })
    .collect();
```

## Dependencies

- **sysinfo** (0.30): Cross-platform system and process information
- **clap** (4.4): Ergonomic command-line argument parsing with derive macros

## Use Cases

- **Development Optimization**: Identify memory-hungry processes during testing
- **System Monitoring**: Quick overview of system resource usage
- **Performance Analysis**: Track CPU consumption of top processes
- **Container Resource Limits**: Monitor processes within constrained environments
- **Scripting**: Easily scriptable CLI output for automation

## Future Enhancement Ideas

- Real-time refresh loop with configurable intervals
- Process filtering by name or PID range
- Export to JSON/CSV for further analysis
- Alert thresholds for resource usage
- Platform-specific optimizations
- Process tree view showing parent-child relationships

## Technical Highlights

### Rust Features Demonstrated
- **Module System**: Organizing code into logical units
- **Pattern Matching**: Using `match` for flexible sorting strategies
- **Iterator Adapters**: Functional programming with `map()` and `collect()`
- **Error Handling**: Validating CLI arguments with graceful error messages
- **Type Safety**: Leveraging Rust's type system with custom enums
- **Idiomatic Rust**: Following Rust conventions and best practices

### Cross-Platform Compatibility
Built with sysinfo's cross-platform support, this utility runs on:
- Linux
- macOS
- Windows
- Various Unix-like systems

## Building for Distribution

To create a portable binary for sharing:

```bash
# Build optimized release
cargo build --release

# Binary is ready at
./target/release/mini_process_monitor

# Optional: Strip debug symbols for smaller size
strip ./target/release/mini_process_monitor
```

## Testing

Run the monitor with various arguments to test functionality:

```bash
# Test memory sorting
./target/release/mini_process_monitor --sort memory --limit 10

# Test CPU sorting
./target/release/mini_process_monitor --sort cpu --limit 5

# Test help
./target/release/mini_process_monitor --help

# Invalid argument (should show error)
./target/release/mini_process_monitor --sort invalid
```

## License

MIT License - Feel free to use, modify, and distribute.

---

**Author**: Ben

This project demonstrates core Rust competencies including systems programming, CLI design, modular architecture, and cross-platform development.
