FROM rust:1.75-alpine AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release

FROM alpine:3.19
RUN apk add --no-cache ca-certificates
COPY --from=builder /app/target/release/obsflow /usr/local/bin/obsflow
COPY config.yaml /etc/obsflow/config.yaml
ENTRYPOINT ["obsflow"]
CMD ["--config", "/etc/obsflow/config.yaml"]