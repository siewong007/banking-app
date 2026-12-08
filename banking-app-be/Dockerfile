# Multi-stage Docker build for Rust banking system - Optimized
FROM rust:1.98-bookworm AS builder

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy dependency files for caching
COPY Cargo.toml Cargo.lock ./

# Create dummy src to cache dependencies
RUN mkdir src && \
    echo "fn main() {}" > src/main.rs && \
    echo "" > src/lib.rs

# Build dependencies only (this layer will be cached)
RUN cargo build --release

# Copy actual source code
COPY src ./src
COPY migrations ./migrations
COPY config ./config
COPY templates ./templates

# Touch source files to force rebuild and build the application
RUN touch src/lib.rs src/main.rs && \
    cargo build --release && \
    strip target/release/banking-system

# Runtime stage - Use Debian slim for glibc compatibility
FROM debian:bookworm-slim

# Install only runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    tzdata \
    libssl3 \
    libpq5 \
    wget \
    && rm -rf /var/lib/apt/lists/*

# Create app user for security
RUN groupadd -g 1000 appuser && \
    useradd -r -u 1000 -g appuser -s /bin/sh appuser

WORKDIR /app

# Copy the built binary from builder
COPY --from=builder /app/target/release/banking-system /app/banking-system

# Copy configuration, templates, and migrations
COPY --from=builder /app/config /app/config
COPY --from=builder /app/templates /app/templates
COPY --from=builder /app/migrations /app/migrations

# Create necessary directories
RUN mkdir -p /app/logs && \
    chown -R appuser:appuser /app

# Switch to non-root user
USER appuser

EXPOSE 8080

# Health check - using built-in /bin/sh instead of curl
HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 \
    CMD /bin/sh -c "wget --no-verbose --tries=1 --spider http://localhost:8080/api/v1/health || exit 1"

CMD ["./banking-system"]
