FROM rust:1-slim-bookworm AS builder
WORKDIR /app

COPY . .
RUN cargo install --path .

FROM debian:bookworm-slim

WORKDIR /app
COPY --from=builder /usr/local/cargo/bin/backend /usr/local/bin/backend
COPY config.toml /app/config.toml
COPY static ./static
CMD ["backend"]
