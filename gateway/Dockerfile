# Multi-stage build for Rust API Gateway

# Build stage
FROM rust:slim AS builder

WORKDIR /app

# Install dependencies
RUN apt-get update --allow-insecure-repositories || apt-get update && \
    apt-get install -y --allow-unauthenticated \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy manifests
COPY Cargo.toml ./

# Create dummy main to cache dependencies
RUN mkdir src && \
    echo "fn main() {}" > src/main.rs && \
    echo "pub fn dummy() {}" > src/lib.rs

# Build dependencies (cached layer)
# This will create Cargo.lock
RUN cargo build --release && \
    rm -rf src target/release/deps/epic*

# Copy source code and migrations
COPY src ./src
COPY tests ./tests
COPY migrations ./migrations

# Build application
RUN touch src/lib.rs src/main.rs && \
    cargo build --release

# Runtime stage
FROM debian:bookworm-slim

WORKDIR /app

# Install runtime dependencies (including curl for healthcheck)
RUN apt-get update --allow-insecure-repositories || apt-get update && \
    apt-get install -y --allow-unauthenticated \
    ca-certificates \
    libssl3 \
    curl \
    && rm -rf /var/lib/apt/lists/*

# Copy binary from builder
COPY --from=builder /app/target/release/epic-rag-gateway /app/epic-rag-gateway

# Copy migrations and environment template
COPY --from=builder /app/migrations /app/migrations
COPY .env.example /app/.env.example

# Expose port
EXPOSE 8080

# Health check
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD curl -f http://localhost:8080/health || exit 1

# Run the binary
CMD ["/app/epic-rag-gateway"]
