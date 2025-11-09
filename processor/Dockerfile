# Multi-stage build for Epic RAG Document Processor

# Build stage
FROM rust:slim as builder

WORKDIR /app

# Install build dependencies
RUN apt-get update && \
    apt-get install -y pkg-config libssl-dev && \
    rm -rf /var/lib/apt/lists/*

# Copy dependency manifests
COPY processor/Cargo.toml processor/Cargo.lock* ./

# Create dummy source to cache dependencies
RUN mkdir src && \
    echo "fn main() {}" > src/main.rs && \
    echo "pub fn lib() {}" > src/lib.rs && \
    cargo build --release && \
    rm -rf src

# Copy actual source code
COPY processor/src ./src

# Touch source files to ensure rebuild
RUN touch src/main.rs src/lib.rs

# Build release binary with memory constraints
# Limit parallel jobs to reduce memory usage
ENV CARGO_BUILD_JOBS=1
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

WORKDIR /app

# Install runtime dependencies (including curl for healthcheck)
RUN apt-get update && \
    apt-get install -y ca-certificates libssl3 curl && \
    rm -rf /var/lib/apt/lists/*

# Copy binary from builder
COPY --from=builder /app/target/release/processor /usr/local/bin/processor

# Create temp upload directory
RUN mkdir -p /tmp/processor_uploads

# Expose port
EXPOSE 8081

# Health check
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD curl -f http://localhost:8081/health || exit 1

# Run as non-root user
RUN useradd -m -u 1000 processor && \
    chown -R processor:processor /app /tmp/processor_uploads
USER processor

# Start server
CMD ["processor"]
