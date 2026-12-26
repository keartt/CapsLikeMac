#!/bin/sh
set -eu
cd "$(dirname "$0")"
export PATH="$(brew --prefix rustup)/bin:$PATH"
rustup toolchain install stable --profile minimal --target x86_64-pc-windows-gnu
cargo +stable test
cargo +stable build --release --target x86_64-pc-windows-gnu
mkdir -p dist
cp target/x86_64-pc-windows-gnu/release/win-caps-mac.exe startup-*.cmd dist/
file dist/win-caps-mac.exe
