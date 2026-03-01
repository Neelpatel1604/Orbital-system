use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// Lock-free stats collector using atomics for counters and a crossbeam
/// channel for latency samples that the reporter thread drains each interval.
pub struct StatsCollector {
    pub processed: AtomicU64,
    pub dropped: AtomicU64,
    latency_tx: crossbeam_channel::Sender<u64>,
    latency_rx: crossbeam_channel::Receiver<u64>,
}

impl StatsCollector {
    pub fn new() -> Self {
        // Bounded channel acts as a reservoir -- if the reporter can't keep up
        // we silently drop the oldest samples (acceptable for stats).
        let (latency_tx, latency_rx) = crossbeam_channel::bounded(1_048_576);
        Self {
            processed: AtomicU64::new(0),
            dropped: AtomicU64::new(0),
            latency_tx,
            latency_rx,
        }
    }

    /// Called from the processing thread. Records a single latency sample in
    /// nanoseconds. Non-blocking: drops the sample if the stats channel is full.
    #[inline]
    pub fn record_latency_nanos(&self, nanos: u64) {
        let _ = self.latency_tx.try_send(nanos);
    }

    /// Drains all pending latency samples, computes percentiles, and prints a
    /// summary line. Meant to be called once per reporting interval from the
    /// main thread.
    pub fn report(&self, elapsed: Duration, prev_processed: u64, prev_dropped: u64) {
        let total_processed = self.processed.load(Ordering::Relaxed);
        let total_dropped = self.dropped.load(Ordering::Relaxed);
        let interval_processed = total_processed - prev_processed;
        let interval_dropped = total_dropped - prev_dropped;

        let mut samples: Vec<u64> = Vec::with_capacity(self.latency_rx.len());
        while let Ok(s) = self.latency_rx.try_recv() {
            samples.push(s);
        }
        samples.sort_unstable();

        let pps = interval_processed as f64 / elapsed.as_secs_f64();

        if samples.is_empty() {
            println!(
                "[stats] processed={total_processed}  dropped={total_dropped}  \
                 pps={pps:.0}  (no latency samples this interval)"
            );
            return;
        }

        let p50 = percentile(&samples, 50.0);
        let p99 = percentile(&samples, 99.0);
        let p999 = percentile(&samples, 99.9);
        let mean = samples.iter().sum::<u64>() as f64 / samples.len() as f64;

        println!(
            "[stats] processed={total_processed}  dropped={total_dropped}  \
             pps={pps:.0}  mean={mean:.0}ns  p50={p50}ns  p99={p99}ns  p99.9={p999}ns  \
             interval_drop={interval_dropped}"
        );
    }
}

fn percentile(sorted: &[u64], p: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let idx = ((p / 100.0) * (sorted.len() as f64 - 1.0)).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

/// Shared handle that the main thread uses to periodically report.
pub struct StatsReporter<'a> {
    stats: &'a StatsCollector,
    last_report: Instant,
    prev_processed: u64,
    prev_dropped: u64,
}

impl<'a> StatsReporter<'a> {
    pub fn new(stats: &'a StatsCollector) -> Self {
        Self {
            stats,
            last_report: Instant::now(),
            prev_processed: 0,
            prev_dropped: 0,
        }
    }

    pub fn tick(&mut self) {
        let now = Instant::now();
        let elapsed = now - self.last_report;
        self.stats
            .report(elapsed, self.prev_processed, self.prev_dropped);
        self.prev_processed = self.stats.processed.load(Ordering::Relaxed);
        self.prev_dropped = self.stats.dropped.load(Ordering::Relaxed);
        self.last_report = now;
    }
}
