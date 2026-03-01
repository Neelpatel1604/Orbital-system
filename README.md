

# Product Requirements Document: Project Orbital-Stream

## 1. Executive Summary

**Objective:** Design and implement a high-throughput, ultra-low-latency telemetry ingestion microservice capable of processing real-time state data from remote orbital assets.
**Context:** ConstellationOS requires a fault-tolerant backend to handle massive streams of hardware data without dropping packets or spiking latency. This project demonstrates the ability to bridge embedded hardware networks (like STM32 microcontrollers generating sensor data) with scalable, cloud-native backend infrastructure.

## 2. System Architecture

The system follows a Single-Producer, Single-Consumer (SPSC) asynchronous pipeline to isolate network I/O from payload processing.

* **Data Source (The "Satellites"):** A local Python/Go script simulating high-frequency UDP packet bursts.
* **Transport Layer:** Lossy UDP connection over `localhost` (simulating aerospace constraints).
* **Ingestion Node (Rust):**
* **Network Thread:** Binds to the UDP socket, captures raw byte arrays, and pushes them to a memory channel.
* **Lock-Free Queue:** A ring buffer connecting the network thread to the processing thread without standard mutexes.
* **Processing Thread:** Pops byte arrays, applies zero-copy deserialization, and validates the data.



## 3. Core Requirements

### Functional Requirements

* **Ingest UDP Packets:** The system must listen on a designated port and accept inbound UDP datagrams continuously.
* **Zero-Copy Deserialization:** The system must read sensor values (Battery Voltage, CPU Temp, Altitude, Timestamp) directly from the incoming byte buffer using FlatBuffers.
* **Graceful Degradation:** If the processing thread falls behind the network thread, the system must drop the oldest packets rather than crashing or blocking the network listener.

### Non-Functional Requirements (Performance & Scale)

* **Latency:** The p99 processing latency (from socket receive to parsed data) must be **< 500 microseconds**.
* **Throughput:** Must sustain **100,000+ packets per second** on a single CPU core.
* **Memory Footprint:** Must operate without a Garbage Collector to ensure deterministic execution times.

## 4. Technology Stack

| Component | Selection | Justification |
| --- | --- | --- |
| **Core Language** | Rust | Provides C++ level performance and deterministic memory management (no GC pauses) with strict thread-safety guarantees. |
| **Concurrency** | `crossbeam-channel` | High-performance, lock-free queues for passing messages between the I/O and processing threads. |
| **Serialization** | FlatBuffers | Allows direct memory access to structured data without a parsing/allocation step, drastically reducing CPU cycles compared to JSON or standard Protobuf. |
| **Observability** | `cargo-flamegraph` | Essential for identifying instruction-level bottlenecks and proving the system's efficiency during the technical review. |

## 5. Key Engineering Challenges & Solutions

### Challenge 1: Context Switching and Lock Contention

Standard multi-threading uses mutexes (locks). When thousands of packets arrive per second, threads spend more time fighting over the lock than processing data, causing latency to spike.
**Solution:** Implement the Actor/Disruptor model using an unbounded, lock-free MPSC (Multi-Producer, Single-Consumer) or SPSC channel. The network thread simply writes to memory, and the worker thread reads from it independently.

### Challenge 2: Parsing Overhead

Converting a stream of bytes into a string, and then parsing that string into a JSON object, requires dynamic memory allocation—a massive performance killer in real-time systems.
**Solution:** Use FlatBuffers. The embedded source packs the data into a strict binary layout. The Rust backend receives the exact memory block and casts a pointer over it. Reading `battery_voltage` is as fast as reading a local variable.

## 6. Deployment & Cloud Strategy

While this demo runs locally, the architecture must be designed for modern cloud environments.

* **Containerization:** The final Rust binary will be packaged in a minimal, scratch Docker image (often under 10MB).
* **Cloud-Native Readiness:** The stateless design ensures it can be easily deployed via Kubernetes on GCP or AWS, allowing horizontal scaling by spinning up more ingestion pods behind a UDP load balancer as the satellite constellation grows.

## 7. Success Metrics & Interview Deliverables

To successfully prove this architecture to the ConstellationOS team, the following artifacts will be delivered:

1. **The Codebase:** Clean, documented Rust code showing the architectural separation of concerns.
2. **The Stress Test Script:** The simulated embedded telemetry generator.
3. **The Flamegraph:** A visual profiling chart proving that the majority of CPU time is spent on actual I/O, not waiting on locks or memory allocations.

