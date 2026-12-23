# syntax=docker/dockerfile:1
FROM rust:1.100.1-slim-bookworm AS build
WORKDIR /src
COPY . .
# The build cache outlives this build. It needs an id per service, or services
# would share binaries. `touch` makes Cargo rebuild our crates every time: it
# compares dates, and an older checkout would otherwise get the newer binary.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,id={{project-name}}-target,target=/src/target,sharing=locked \
    find crates -type f -exec touch {} + && \
    cargo build --release --locked --bin server && cp target/release/server /server

FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=build /server /server
ENV LISTEN_ADDR=0.0.0.0:8080 METRICS_ADDR=0.0.0.0:9090 SHUTDOWN_DELAY_SECS=5
EXPOSE 8080 9090
ENTRYPOINT ["/server"]
