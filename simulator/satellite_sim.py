#!/usr/bin/env python3
"""
Simulated satellite telemetry generator.

Pre-computes a pool of FlatBuffer-encoded packets, then blasts the raw bytes
over UDP in a tight sendto loop.  This removes the FlatBuffer builder from the
hot path and lets Python saturate the socket at 100k+ pps.

Usage:
    python satellite_sim.py --host 127.0.0.1 --port 9090 --rate 100000 --duration 10
"""

import argparse
import random
import socket
import time

import flatbuffers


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
# ---------------------------------------------------------------------------

POOL_SIZE = 1024


def build_telemetry_packet(
    battery_voltage: float,
    cpu_temp: float,
    altitude: float,
    timestamp: int,
    asset_id: int,
) -> bytes:
    """Build a FlatBuffer binary for one TelemetryPacket."""
    builder = flatbuffers.Builder(128)

    builder.StartObject(5)
    builder.PrependFloat32Slot(0, battery_voltage, 0.0)
    builder.PrependFloat32Slot(1, cpu_temp, 0.0)
    builder.PrependFloat32Slot(2, altitude, 0.0)
    builder.PrependUint64Slot(3, timestamp, 0)
    builder.PrependUint32Slot(4, asset_id, 0)

    packet = builder.EndObject()
    builder.Finish(packet)

    return bytes(builder.Output())


def build_packet_pool(num_assets: int) -> list[bytes]:
    """Pre-compute a pool of realistic telemetry packets so the hot loop
    only has to call sendto() on pre-built byte buffers."""
    print(f"[sim] pre-computing {POOL_SIZE} packets ...")
    pool = []
    for _ in range(POOL_SIZE):
        pkt = build_telemetry_packet(
            battery_voltage=round(random.uniform(3.0, 4.2), 2),
            cpu_temp=round(random.uniform(20.0, 80.0), 1),
            altitude=round(random.uniform(200.0, 600.0), 1),
            timestamp=int(time.time_ns()),
            asset_id=random.randint(1, num_assets),
        )
        pool.append(pkt)
    return pool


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
        default=200,
        help="Packets sent per burst before yielding",
    )
    parser.add_argument(
        "--assets",
        type=int,
        default=8,
        help="Number of simulated satellite assets",
    )
    args = parser.parse_args()

    # --- Pre-compute phase (all FlatBuffer work happens here) ---
    pool = build_packet_pool(args.assets)
    pool_len = len(pool)

    sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    # Bump the kernel send buffer so we don't drop packets on the sender side.
    try:
        sock.setsockopt(socket.SOL_SOCKET, socket.SO_SNDBUF, 4 * 1024 * 1024)
    except OSError:
        pass
    dest = (args.host, args.port)
    sendto = sock.sendto  # local ref avoids attribute lookup per call

    total_packets = args.rate * args.duration
    burst = args.burst_size
    delay_per_burst = burst / args.rate if args.rate > 0 else 0

    print(f"[sim] target={args.host}:{args.port}  rate={args.rate} pps  "
          f"duration={args.duration}s  total={total_packets}  "
          f"burst={burst}  pool={pool_len}")

    # --- Hot loop: only sendto() calls, no FlatBuffer construction ---
    sent = 0
    errors = 0
    idx = 0
    t_start = time.perf_counter()
    next_burst_time = t_start

    while sent < total_packets:
        now = time.perf_counter()
        if now < next_burst_time:
            continue

        for _ in range(burst):
            if sent >= total_packets:
                break
            try:
                sendto(pool[idx], dest)
                sent += 1
            except OSError:
                errors += 1
            idx += 1
            if idx >= pool_len:
                idx = 0

        next_burst_time += delay_per_burst

    elapsed = time.perf_counter() - t_start
    actual_rate = sent / elapsed if elapsed > 0 else 0
    print(f"[sim] done. sent={sent}  errors={errors}  elapsed={elapsed:.2f}s  "
          f"actual_rate={actual_rate:.0f} pps")

    sock.close()


if __name__ == "__main__":
    main()
