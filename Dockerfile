FROM rust:1-slim-bookworm as builder

WORKDIR /usr/src/matrix-bot
RUN apt-get update && apt-get install -y pkg-config libssl-dev libsqlite3-dev && rm -rf /var/lib/apt/lists/*
COPY . .
RUN cargo install --path .

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y libssl-dev ca-certificates libsqlite3-0 && rm -rf /var/lib/apt/lists/*
COPY --from=builder /usr/local/cargo/bin/matrix-bot /usr/local/bin/matrix-bot
COPY links.json /usr/local/bin/links.json

WORKDIR /usr/local/bin
CMD ["matrix-bot"]
