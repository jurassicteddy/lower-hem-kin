#!/bin/sh
# Builds the web version into dist/.
# Needs: rustup target add wasm32-unknown-unknown
#        cargo install wasm-bindgen-cli --version 0.2.131
set -eu
cd "$(dirname "$0")/.."
PATH="$PATH:$HOME/.cargo/bin" # where cargo install puts wasm-bindgen
cargo build --release --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir dist \
  "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/lower-hem-kin.wasm"
cp web/index.html dist/
echo "Built dist/. Serve it with: python3 -m http.server -d dist 8000"
