# ===== Stage 1: Build =====
FROM rust:slim-bookworm AS builder

RUN apt-get update && \
    apt-get install -y --no-install-recommends libpq-dev pkg-config && \
    rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy manifests first for dependency caching
COPY Cargo.toml ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && echo "pub fn lib() {}" > src/lib.rs
RUN cargo build --release 2>/dev/null || true
RUN rm -rf src

# Copy actual source code
ARG CACHEBUST=1
COPY src/ src/

# Touch source files to invalidate cargo cache and force rebuild
RUN touch -c src/main.rs src/lib.rs && cargo build --release

# Verify binary is not trivially small (should be >1MB for a real actix app)
RUN ls -la target/release/rust-blog && test $(stat -c%s target/release/rust-blog) -gt 1000000

# ===== Stage 2: Runtime =====
FROM debian:bookworm-slim

RUN apt-get update && \
    apt-get install -y --no-install-recommends libpq5 ca-certificates && \
    rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy binary from builder
COPY --from=builder /app/target/release/rust-blog .

# Copy templates and static files
COPY templates/ templates/
COPY static/ static/

# Copy migrations for reference
COPY migrations/ migrations/

# Clean up macOS artifacts
RUN find /app -name '.DS_Store' -delete

EXPOSE 8080

ENV SERVER_HOST=0.0.0.0
ENV SERVER_PORT=8080
ENV RUST_LOG=rust_blog=info,actix_web=info

CMD ["./rust-blog"]
