FROM rust:latest as builder

WORKDIR /app

COPY . .

RUN cargo build --release

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    libpq5 \
    && rm -rf /var/lib/apt/lists/*

RUN useradd -r -s /bin/false apiuser

WORKDIR /app

COPY --from=builder /app/target/release/airbnb ./api

RUN chown -R apiuser:apiuser /app

ENV DATABASE_URL=postgres://postgres:airbnb@172.17.0.1:5432/airbnb

USER apiuser

EXPOSE 8080

CMD ["./api"]