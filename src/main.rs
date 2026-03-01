mod ingestion;
mod processor;
mod stats;
mod telemetry_generated;

use std::sync::Arc;
use std::thread;
use std::time::Duration;

use clap::Parser;

use crate::ingestion::run_network_thread;
use crate::processor::run_processing_thread;
use crate::stats::{StatsCollector, StatsReporter};

#[derive(Parser)]
#[command(name = "orbital-stream")]
#[command(about = "High-throughput telemetry ingestion for orbital assets")]
struct Cli {
    /// UDP port to listen on
    #[arg(short, long, default_value_t = 9090)]
    port: u16,

    /// Bounded channel capacity (number of packets)
    #[arg(short, long, default_value_t = 1_048_576)]
    channel_capacity: usize,

    /// Stats reporting interval in milliseconds
    #[arg(short, long, default_value_t = 1000)]
    stats_interval_ms: u64,
}

fn main() {
    let cli = Cli::parse();

    println!("=== orbital-stream ===");
    println!(
        "port={} channel_capacity={} stats_interval={}ms",
        cli.port, cli.channel_capacity, cli.stats_interval_ms
    );

    let stats = Arc::new(StatsCollector::new());
    let (tx, rx) = crossbeam_channel::bounded(cli.channel_capacity);

    // Spawn the network I/O thread.
    let net_stats = Arc::clone(&stats);
    let net_port = cli.port;
    let _net_handle = thread::Builder::new()
        .name("net-io".into())
        .spawn(move || {
            if let Err(e) = run_network_thread(net_port, tx, net_stats) {
                eprintln!("[fatal] network thread failed: {e}");
                std::process::exit(1);
            }
        })
        .expect("failed to spawn network thread");

    // Spawn the processing thread.
    let proc_stats = Arc::clone(&stats);
    let _proc_handle = thread::Builder::new()
        .name("processor".into())
        .spawn(move || {
            run_processing_thread(rx, proc_stats);
        })
        .expect("failed to spawn processing thread");

    // Main thread runs the stats reporting loop.
    let interval = Duration::from_millis(cli.stats_interval_ms);
    let mut reporter = StatsReporter::new(&stats);

    loop {
        thread::sleep(interval);
        reporter.tick();
    }
}
