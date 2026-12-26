# syntax=docker/dockerfile:1
# Builds the server and closes it in an image with nothing else, so that it runs
# on any 64-bit Linux. The folder to give to `docker build` is the repository.
# Komodo builds it and publishes it on GitHub Packages: README.md, "Con Komodo".
FROM rust:1.98.1-slim-bookworm AS build
WORKDIR /build
COPY . .

# One file that runs on any Linux, without a C compiler: the linker is the one
# that comes with Rust.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/build/target \
    rustup target add x86_64-unknown-linux-musl \
    && linker=$(find "$(rustc --print sysroot)" -type f -name rust-lld | head -n 1) \
    && CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER="$linker" \
       cargo build --release --locked --package drago-server --target x86_64-unknown-linux-musl \
    && cp target/x86_64-unknown-linux-musl/release/drago-server /drago-server

# The program needs nothing else.
FROM scratch
COPY --from=build --chmod=755 /drago-server /drago-server
USER 65532:65532
ENTRYPOINT ["/drago-server"]
