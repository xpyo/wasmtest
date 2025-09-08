FROM rust:1.81-bookworm AS builder

# Install WasmEdge runtime
RUN curl -sSf https://raw.githubusercontent.com/WasmEdge/WasmEdge/master/utils/install.sh | bash -s -- -e all

WORKDIR /app
COPY . .

RUN cargo build --release

FROM debian:13-slim
WORKDIR /app

# Copy WasmEdge runtime
COPY --from=builder /root/.wasmedge /usr/local/

# Copy Rust binary
COPY --from=builder /app/target/release/backend /app/backend
COPY hello.wasm /app/hello.wasm

CMD ["./backend"]
