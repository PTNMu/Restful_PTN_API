FROM rust:1-bookworm AS builder
WORKDIR /app

COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs \
    && cargo build --release --locked

COPY src ./src
RUN touch src/main.rs && cargo build --release --locked

FROM debian:bookworm-slim
WORKDIR /app

COPY --from=builder /app/target/release/ptn_rest_api /usr/local/bin/ptn_rest_api
COPY data/seed.json ./data/seed.json

ENV HOST=0.0.0.0 \
    PORT=8080 \
    DATABASE_URL=sqlite:/tmp/ptn.db?mode=rwc

EXPOSE 8080
CMD ["ptn_rest_api"]
