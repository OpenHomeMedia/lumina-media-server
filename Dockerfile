# Stage 1: Build Backend
FROM rust:1.82-slim-bookworm as builder-rust
WORKDIR /app
RUN apt-get update && apt-get install -y pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*
COPY . .
RUN cargo build --release -p lumina-server

# Stage 2: Build Frontend
FROM node:18-slim as builder-node
WORKDIR /app
COPY lumina-web/package*.json ./
RUN npm ci
COPY lumina-web/ .
RUN npm run build

# Stage 3: Runtime
FROM debian:bookworm-slim
WORKDIR /app

# Install Runtime Deps (FFmpeg, OpenSSL, CA Certs)
RUN apt-get update && apt-get install -y \
    ffmpeg \
    libssl3 \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Copy Backend Binary
COPY --from=builder-rust /app/target/release/lumina-server /usr/local/bin/lumina-server

# Copy Frontend Assets
COPY --from=builder-node /app/dist ./dist

# Env Vars
ENV PORT=3000
ENV DATABASE_URL="sqlite://lumina.db?mode=rwc"

EXPOSE 3000

CMD ["lumina-server"]
