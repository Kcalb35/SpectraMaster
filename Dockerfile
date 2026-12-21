# Stage 1: Build React frontend
FROM node:22-slim AS frontend-builder
RUN corepack enable && corepack prepare pnpm@11.10.0 --activate
WORKDIR /app/frontend
COPY frontend/package.json frontend/pnpm-lock.yaml frontend/pnpm-workspace.yaml ./
RUN pnpm install --frozen-lockfile
COPY frontend/ ./
RUN pnpm build

# Stage 2: Build Rust backend (single binary)
FROM rust:1-slim-bookworm AS backend-builder
RUN apt-get update && apt-get install -y --no-install-recommends gcc libc6-dev ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app/backend
COPY backend/Cargo.toml backend/Cargo.lock ./
# Pre-build dependencies for better Docker layer caching
RUN mkdir src \
    && echo "pub fn _placeholder() {}" > src/lib.rs \
    && echo "fn main() {}" > src/main.rs \
    && cargo build --release \
    && rm -rf src
COPY backend/src ./src
RUN touch src/lib.rs src/main.rs && cargo build --release

# Stage 3: Minimal runtime image
FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && mkdir -p /data/images /app/static

COPY --from=backend-builder /app/backend/target/release/spectra-master /usr/local/bin/spectra-master
COPY --from=frontend-builder /app/frontend/dist /app/static

ENV BIND_ADDR=0.0.0.0:3000 \
    DATA_DIR=/data \
    STATIC_DIR=/app/static \
    TOKIO_WORKER_THREADS=2 \
    RUST_LOG=spectra_master=info,tower_http=info

EXPOSE 3000
VOLUME ["/data"]

ENTRYPOINT ["spectra-master"]
CMD ["serve"]
