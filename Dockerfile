FROM rust:1.85-bookworm AS builder

WORKDIR /build
COPY Cargo.toml Cargo.lock* ./
COPY src/ src/
COPY schemas/ schemas/

RUN cargo build --release

# -----------------------------------------------------------
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /build/target/release/orbital-stream /usr/local/bin/orbital-stream

EXPOSE 9090/udp

ENTRYPOINT ["orbital-stream"]
