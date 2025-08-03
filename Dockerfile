FROM rust:1.80-slim

WORKDIR /app

# Install system dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Copy source code and build
COPY . .
RUN cargo build --release

ENTRYPOINT ["./target/release/toml-reader"]
