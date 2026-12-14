FROM rust:1-slim-bookworm AS builder
WORKDIR /app

COPY . .
RUN cargo install --path crates/app

FROM debian:bookworm-slim

WORKDIR /app
COPY --from=builder /usr/local/cargo/bin/app /usr/local/bin/app
CMD ["app"]

