FROM rust:1.90-bookworm AS build
WORKDIR /workspace
COPY . .
RUN cargo build --release --package edupay-api

FROM debian:bookworm-slim
COPY --from=build /workspace/target/release/edupay-api /usr/local/bin/edupay-api
EXPOSE 8080
CMD ["edupay-api"]
