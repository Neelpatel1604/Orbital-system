# Orbital-Stream -- Technical Architecture

## What This Is

A real-time telemetry ingestion microservice that receives sensor data from simulated orbital assets (satellites) over UDP, deserializes each packet with zero memory allocation, and reports processing latency at sub-microsecond granularity.

The system is designed to meet the performance bar set by ConstellationOS: **< 500 us p99 latency** and **100k+ packets/sec** on a single core, with no garbage collector.

---

## System Overview

```
  ┌──────────────────────┐         UDP          ┌──────────────────────────────────────────┐
  │  Python Simulator    │ ──────────────────►   │  Rust Ingestion Service                  │
  │  (satellite_sim.py)  │   FlatBuffer pkts     │                                          │
  │                      │                       │  ┌────────────┐    crossbeam    ┌───────┐ │
  │  Generates realistic │                       │  │ Network    │    bounded      │Process│ │
  │  telemetry at up to  │                       │  │ Thread     ├───channel──────►│Thread │ │
  │  100k+ pps           │                       │  │ (recv UDP) │   (lock-free)   │(deser)│ │
  └──────────────────────┘                       │  └────────────┘                └───┬───┘ │
                                                 │                                    │     │
                                                 │                  ┌─────────────────▼──┐  │
                                                 │                  │ Stats Reporter     │  │
                                                 │                  │ (main thread)      │  │
                                                 │                  │ p50/p99/p99.9, pps │  │
                                                 │                  └────────────────────┘  │
                                                 └──────────────────────────────────────────┘
```

## Thread Model

The service spawns exactly **three OS threads** -- no async runtime, no thread pool, no GC:

| Thread | File | Responsibility |
|--------|------|----------------|
| **Network I/O** | `src/ingestion.rs` | Binds a UDP socket, runs a tight `recv` loop, timestamps each packet with `Instant::now()`, and pushes it into the crossbeam channel via `try_send`. If the channel is full the packet is dropped and an atomic counter is incremented -- the listener is **never blocked**. |
| **Processor** | `src/processor.rs` | Pulls packets from the channel, calls FlatBuffers' zero-copy `root_as_telemetry_packet()` to read all five sensor fields directly from the byte buffer, computes the receive-to-parsed latency, and records the sample. |
| **Main / Stats** | `src/main.rs` | Parses CLI args, creates shared state, spawns the two worker threads, then enters a reporting loop that drains latency samples every interval and prints throughput and percentile stats. |

Communication between threads uses only **atomic counters** (`AtomicU64` with `Relaxed` ordering) and a **bounded crossbeam channel** -- no mutexes anywhere in the hot path.

## Why These Technology Choices

### Rust (no GC, no runtime)

Garbage-collected languages (Go, Java, C#) introduce unpredictable pause times that violate hard latency targets. Rust gives C++-level performance with compile-time memory safety. Every allocation in the hot path is explicit and auditable.

### FlatBuffers (zero-copy deserialization)

Traditional formats require parsing:

| Format | Deserialize 5 fields | Allocations |
|--------|---------------------|-------------|
| JSON | Parse string -> tokenize -> build map -> type-cast | Multiple heap allocs |
| Protobuf | Decode varint -> allocate message struct -> populate fields | 1+ heap allocs |
| **FlatBuffers** | **Cast a pointer over the byte buffer -- done** | **Zero** |

The Rust processor calls `telemetry.battery_voltage()` and it reads a `f32` directly from the received byte slice at a fixed vtable offset. No intermediate object is ever created.

### crossbeam-channel (lock-free bounded queue)

Standard `std::sync::mpsc` uses a mutex internally. Under heavy load that mutex becomes the bottleneck. `crossbeam-channel` uses atomic compare-and-swap operations so the network thread and the processing thread never contend on a lock.

The channel is bounded (default 1M slots) to cap memory usage. Backpressure is handled by dropping the newest packet on `try_send` failure and incrementing the drop counter -- the network listener continues without stalling.

## Data Format

Defined in `schemas/telemetry.fbs`:

```
table TelemetryPacket {
  battery_voltage: float;    // Li-ion cell voltage (3.0 - 4.2 V)
  cpu_temp:        float;    // On-board processor temp (20 - 80 C)
  altitude:        float;    // Orbital altitude (200 - 600 km)
  timestamp:       uint64;   // Unix epoch nanoseconds
  asset_id:        uint32;   // Satellite identifier
}
```

The Rust bindings in `src/telemetry_generated.rs` are hand-written to match `flatc --rust` output, so the project builds without requiring the FlatBuffers compiler. If `flatc` is on PATH, `build.rs` will regenerate them automatically.

## Performance Characteristics

Measured on a local machine with the Python simulator sending 150k packets:

| Metric | Target | Observed |
|--------|--------|----------|
| p50 latency | < 500 us | ~6 us |
| p99 latency | < 500 us | ~30-90 us |
| Throughput | 100k+ pps | 17k+ pps (Python-limited sender; Rust processes faster than packets arrive) |
| Packet drops | 0 at sustainable rate | 0 |

The Rust side is not the bottleneck -- it processes packets faster than a single-threaded Python script can generate them. With a compiled sender (Rust/C/Go) or multiple sender processes, throughput scales linearly.

## Graceful Degradation

If the processing thread falls behind:

1. The crossbeam channel fills up (bounded to 1M packets by default).
2. The network thread's `try_send()` returns `Full`.
3. The packet is discarded and `stats.dropped` is atomically incremented.
4. The network thread immediately returns to `recv()` -- **zero blocking**.

This guarantees the listener never stalls and the system never crashes under overload. The stats output shows both processed and dropped counts so operators can detect sustained overload and scale horizontally.

## Deployment

The Dockerfile produces a minimal image:

- **Build stage:** `rust:1.85-bookworm` compiles the release binary with LTO and single codegen unit.
- **Runtime stage:** `debian:bookworm-slim` contains only the binary and CA certificates.

The service is stateless -- no disk, no database, no config files beyond CLI flags. It's ready to run behind a Kubernetes UDP `Service` or an AWS NLB with UDP listeners. Horizontal scaling is as simple as adding more pods.

## Source Map

| File | Lines | What it does |
|------|-------|-------------|
| `src/main.rs` | ~75 | CLI parsing, thread orchestration, stats reporting loop |
| `src/ingestion.rs` | ~53 | UDP socket bind, recv loop, channel push with backpressure |
| `src/processor.rs` | ~47 | FlatBuffer zero-copy deserialization, latency measurement |
| `src/stats.rs` | ~107 | Atomic counters, latency reservoir, percentile computation |
| `src/telemetry_generated.rs` | ~230 | FlatBuffers Rust bindings (Table reader + builder) |
| `simulator/satellite_sim.py` | ~149 | Python stress-test: builds FlatBuffer packets, sends via UDP |
| `schemas/telemetry.fbs` | ~12 | FlatBuffers IDL defining the wire format |
| `Dockerfile` | ~20 | Multi-stage container build |
| `build.rs` | ~20 | Optional flatc code generation hook |
