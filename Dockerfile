FROM rust:1-slim-bookworm AS builder
WORKDIR /app

COPY . .
RUN cargo install --path crates/app

FROM debian:bookworm-slim

WORKDIR /app
COPY --from=builder /usr/local/cargo/bin/backend /usr/local/bin/backend
CMD ["backend"]
