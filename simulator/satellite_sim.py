#!/usr/bin/env python3
"""
Simulated satellite telemetry generator.

Constructs FlatBuffer-encoded TelemetryPacket payloads and sends them as
UDP datagrams at a configurable rate.  Designed to stress-test the
orbital-stream Rust ingestion service.

Usage:
    python satellite_sim.py --host 127.0.0.1 --port 9090 --rate 100000 --duration 10
"""

import argparse
import random
import socket
import struct
import time


# ---------------------------------------------------------------------------
# FlatBuffer binary builder for TelemetryPacket
#
# Layout mirrors schemas/telemetry.fbs:
#   table TelemetryPacket {
#       battery_voltage: float;   // VT slot 0 -> voffset 4
#       cpu_temp:        float;   // VT slot 1 -> voffset 6
#       altitude:        float;   // VT slot 2 -> voffset 8
#       timestamp:       uint64;  // VT slot 3 -> voffset 10
#       asset_id:        uint32;  // VT slot 4 -> voffset 12
#   }
#
# We build the binary manually so the simulator has zero dependency on the
# flatc compiler.  The layout is fully compatible with the Rust reader.
# ---------------------------------------------------------------------------

def build_telemetry_packet(
    battery_voltage: float,
    cpu_temp: float,
    altitude: float,
    timestamp: int,
    asset_id: int,
) -> bytes:
    """Build a FlatBuffer binary for one TelemetryPacket."""
    import flatbuffers

    builder = flatbuffers.Builder(128)

    # Fields must be added in reverse vtable order (highest VT first) for
    # correct inline-value layout, though the builder handles slot placement.
    # Start the table with 5 fields.
    builder.StartObject(5)

    # Slot 0: battery_voltage (float, voffset 4)
    builder.PrependFloat32Slot(0, battery_voltage, 0.0)
    # Slot 1: cpu_temp (float, voffset 6)
    builder.PrependFloat32Slot(1, cpu_temp, 0.0)
    # Slot 2: altitude (float, voffset 8)
    builder.PrependFloat32Slot(2, altitude, 0.0)
    # Slot 3: timestamp (uint64, voffset 10)
    builder.PrependUint64Slot(3, timestamp, 0)
    # Slot 4: asset_id (uint32, voffset 12)
    builder.PrependUint32Slot(4, asset_id, 0)

    packet = builder.EndObject()
    builder.Finish(packet)

    return bytes(builder.Output())


def main():
    parser = argparse.ArgumentParser(
        description="Orbital asset telemetry simulator"
    )
    parser.add_argument("--host", default="127.0.0.1", help="Target host")
    parser.add_argument("--port", type=int, default=9090, help="Target UDP port")
    parser.add_argument(
        "--rate",
        type=int,
        default=100_000,
        help="Target packets per second",
    )
    parser.add_argument(
        "--duration", type=int, default=10, help="Duration in seconds"
    )
    parser.add_argument(
        "--burst-size",
        type=int,
        default=50,
        help="Packets sent per burst before yielding",
    )
    parser.add_argument(
        "--assets",
        type=int,
        default=8,
        help="Number of simulated satellite assets",
    )
    args = parser.parse_args()

    sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    dest = (args.host, args.port)

    total_packets = args.rate * args.duration
    burst = args.burst_size
    delay_per_burst = burst / args.rate if args.rate > 0 else 0

    print(f"[sim] target={args.host}:{args.port}  rate={args.rate} pps  "
          f"duration={args.duration}s  total={total_packets}")

    sent = 0
    t_start = time.perf_counter()
    next_burst_time = t_start

    while sent < total_packets:
        now = time.perf_counter()
        if now < next_burst_time:
            # Busy-wait for sub-millisecond precision (sleep is too coarse at
            # 100k+ pps).
            continue

        for _ in range(burst):
            if sent >= total_packets:
                break
            asset_id = random.randint(1, args.assets)
            pkt = build_telemetry_packet(
                battery_voltage=round(random.uniform(3.0, 4.2), 2),
                cpu_temp=round(random.uniform(20.0, 80.0), 1),
                altitude=round(random.uniform(200.0, 600.0), 1),
                timestamp=int(time.time_ns()),
                asset_id=asset_id,
            )
            try:
                sock.sendto(pkt, dest)
                sent += 1
            except OSError as e:
                print(f"[sim] send error: {e}")

        next_burst_time += delay_per_burst

    elapsed = time.perf_counter() - t_start
    actual_rate = sent / elapsed if elapsed > 0 else 0
    print(f"[sim] done. sent={sent}  elapsed={elapsed:.2f}s  "
          f"actual_rate={actual_rate:.0f} pps")

    sock.close()


if __name__ == "__main__":
    main()
