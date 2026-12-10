FROM rust:1.90-bookworm AS build
WORKDIR /workspace
COPY . .
RUN cargo build --release --package edupay-worker
FROM debian:bookworm-slim
COPY --from=build /workspace/target/release/edupay-worker /usr/local/bin/edupay-worker
CMD ["edupay-worker"]
