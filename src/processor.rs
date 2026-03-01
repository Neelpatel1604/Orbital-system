use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Instant;

use crossbeam_channel::Receiver;

use crate::ingestion::TimestampedPacket;
use crate::stats::StatsCollector;
use crate::telemetry_generated::root_as_telemetry_packet;

/// Runs the processing loop. Receives timestamped byte buffers from the
/// channel, performs zero-copy FlatBuffer deserialization, validates the data,
/// records latency, and increments the processed counter.
pub fn run_processing_thread(rx: Receiver<TimestampedPacket>, stats: Arc<StatsCollector>) {
    loop {
        let packet = match rx.recv() {
            Ok(p) => p,
            Err(_) => {
                println!("[processor] channel closed, shutting down");
                return;
            }
        };

        // Zero-copy deserialization -- flatbuffers reads directly from the
        // byte slice without allocating intermediate structures.
        match root_as_telemetry_packet(&packet.data) {
            Ok(telemetry) => {
                // Touch every field to prove the data is accessible and to
                // give the optimizer a reason to keep the deserialization.
                let _bv = telemetry.battery_voltage();
                let _ct = telemetry.cpu_temp();
                let _alt = telemetry.altitude();
                let _ts = telemetry.timestamp();
                let _id = telemetry.asset_id();

                // Latency: time from socket recv to end of deserialization.
                let latency = Instant::now() - packet.received_at;
                stats.record_latency_nanos(latency.as_nanos() as u64);
                stats.processed.fetch_add(1, Ordering::Relaxed);
            }
            Err(e) => {
                eprintln!("[processor] invalid flatbuffer: {e}");
                stats.processed.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
}
