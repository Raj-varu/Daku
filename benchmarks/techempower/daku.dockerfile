# Multi-stage TechEmpower Dockerfile for Daku
FROM rust:1.85-slim AS builder

WORKDIR /daku
COPY . .

# Build Daku pure-Rust toolchain and compile server.daku to a standalone native Linux binary
RUN cargo build --release --workspace \
    && ./target/release/daku build benchmarks/techempower/server.daku -o /daku/daku_techempower

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /daku/daku_techempower /app/daku_techempower
COPY daku.config /app/daku.config

EXPOSE 8080
ENTRYPOINT ["/app/daku_techempower"]
