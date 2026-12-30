FROM rust:1-slim-bookworm AS builder
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev unzip
WORKDIR /src
COPY . .
RUN if [ ! -f Cargo.toml ]; then unzip -oq sales-system.zip && cd sales-system; fi \
 && cargo build --release \
 && mkdir /out && cp -r target/release/sales-system migrations /out/

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*
COPY --from=builder /out/sales-system /usr/local/bin/sales-system
COPY --from=builder /out/migrations /app/migrations
RUN mkdir -p /app/data
WORKDIR /app
EXPOSE 8000
CMD ["/usr/local/bin/sales-system"]
