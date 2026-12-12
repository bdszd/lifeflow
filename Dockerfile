# Build from the repository root so Cargo can see the workspace and migrations.
FROM rust:1-bookworm AS builder
WORKDIR /app

COPY Cargo.toml ./
COPY Cargo.lock ./
COPY apps/api/Cargo.toml ./apps/api/Cargo.toml
COPY apps/api/src ./apps/api/src
COPY migrations ./migrations
COPY apps/web ./apps/web

RUN cargo build --locked --release -p lifeflow-api

FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/lifeflow-api /usr/local/bin/lifeflow-api
COPY --from=builder /app/apps/web /app/web

ENV RUST_LOG=lifeflow_api=info,tower_http=info
# The service only needs read access to its bundled binary and static assets.
USER 10001:10001
CMD ["lifeflow-api"]
