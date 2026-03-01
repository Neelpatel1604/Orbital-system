use std::net::UdpSocket;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Instant;

use crossbeam_channel::Sender;

use crate::stats::StatsCollector;

/// Payload that travels through the lock-free channel from the network thread
/// to the processing thread.
pub struct TimestampedPacket {
    pub data: Vec<u8>,
    pub received_at: Instant,
}

const RECV_BUF_SIZE: usize = 2048;

/// Runs the network I/O loop. Binds to the given port, continuously receives
/// UDP datagrams, timestamps them, and pushes them into the crossbeam channel.
///
/// When the channel is full the packet is silently dropped and the drop counter
/// is incremented -- the network listener is never blocked.
pub fn run_network_thread(
    port: u16,
    tx: Sender<TimestampedPacket>,
    stats: Arc<StatsCollector>,
) -> std::io::Result<()> {
    let socket = UdpSocket::bind(format!("0.0.0.0:{port}"))?;
    println!("[ingestion] listening on 0.0.0.0:{port}");

    let mut buf = [0u8; RECV_BUF_SIZE];

    loop {
        let n = match socket.recv(&mut buf) {
            Ok(n) => n,
            Err(e) => {
                eprintln!("[ingestion] recv error: {e}");
                continue;
            }
        };

        let received_at = Instant::now();
        let data = buf[..n].to_vec();

        let packet = TimestampedPacket { data, received_at };

        if tx.try_send(packet).is_err() {
            stats.dropped.fetch_add(1, Ordering::Relaxed);
        }
    }
}
