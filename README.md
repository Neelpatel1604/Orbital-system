# Orbital-Stream

High-throughput, ultra-low-latency telemetry ingestion microservice for orbital assets.
Built in Rust with zero-copy FlatBuffers deserialization and lock-free concurrency.

---

## Prerequisites

| Tool | Version | Notes |
|------|---------|-------|
| **Rust** | 1.75+ | [Install via rustup](https://rustup.rs/) |
| **Python** | 3.9+ | For the satellite simulator |
| **Docker** *(optional)* | 20+ | Only needed for containerized deployment |

## Quick Start

### 1. Build the ingestion service

```bash
cargo build --release
```

The optimized binary lands in `target/release/orbital-stream`.

### 2. Run the ingestion service

```bash
cargo run --release
```

Default settings: listens on UDP port **9090**, 1M-slot channel, stats printed every 1 second.

Override any default with CLI flags:

```bash
cargo run --release -- --port 8080 --channel-capacity 2097152 --stats-interval-ms 500
```

| Flag | Default | Description |
|------|---------|-------------|
| `--port`, `-p` | `9090` | UDP port to listen on |
| `--channel-capacity`, `-c` | `1048576` | Bounded channel size (packets) |
| `--stats-interval-ms`, `-s` | `1000` | How often to print stats (ms) |

### 3. Install the simulator dependencies

```bash
cd simulator
pip install -r requirements.txt
```

### 4. Run the satellite simulator

Open a **second terminal** and fire packets at the running service:

```bash
python simulator/satellite_sim.py --rate 100000 --duration 10
```

| Flag | Default | Description |
|------|---------|-------------|
| `--host` | `127.0.0.1` | Target host |
| `--port` | `9090` | Target UDP port |
| `--rate` | `100000` | Target packets per second |
| `--duration` | `10` | Test duration in seconds |
| `--burst-size` | `50` | Packets per send burst |
| `--assets` | `8` | Number of simulated satellites |

### 5. Read the output

The ingestion service prints a stats line every interval:

```
[stats] processed=150000  dropped=0  pps=17581  mean=15050ns  p50=6400ns  p99=30300ns  p99.9=2422600ns  interval_drop=0
```

- **processed** -- total packets deserialized since startup
- **dropped** -- total packets dropped due to backpressure
- **pps** -- packets per second in the last interval
- **p50 / p99 / p99.9** -- processing latency percentiles (socket recv to deserialized data)

## Docker

Build and run the containerized service:

```bash
docker build -t orbital-stream .
docker run --rm -p 9090:9090/udp orbital-stream
```

Then run the simulator from the host as usual -- it sends to `127.0.0.1:9090`.

## Project Layout

```
orbital-stream/
├── Cargo.toml                   # Rust dependencies and release profile
├── build.rs                     # Auto-regenerates FlatBuffer code if flatc is installed
├── Dockerfile                   # Multi-stage build -> slim Debian image
├── schemas/
│   └── telemetry.fbs            # FlatBuffers schema (the wire format definition)
├── src/
│   ├── main.rs                  # Entry point: CLI, thread spawning, stats loop
│   ├── ingestion.rs             # Network thread: UDP recv + channel push
│   ├── processor.rs             # Processing thread: FlatBuffer deserialization
│   ├── stats.rs                 # Lock-free latency & throughput tracking
│   └── telemetry_generated.rs   # FlatBuffers Rust bindings
└── simulator/
    ├── requirements.txt         # Python dependency (flatbuffers)
    └── satellite_sim.py         # Satellite telemetry stress-test generator
```

## Profiling with Flamegraphs

Install `cargo-flamegraph` and generate a flamegraph while the simulator is running:

```bash
cargo install flamegraph
cargo flamegraph -- --port 9090
# In another terminal: python simulator/satellite_sim.py --rate 100000 --duration 10
```

The resulting `flamegraph.svg` shows where CPU time is spent, proving most cycles go to actual I/O rather than locks or allocations.

## See Also

- [TECHNICAL.md](TECHNICAL.md) -- Architecture deep-dive for technical reviewers
