#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:/opt/node/bin:$PATH"
cargo build -p k1-sim-wasm --target wasm32-unknown-unknown --release
mkdir -p client/public/wasm server/wasm
wasm-bindgen --target web --out-dir client/public/wasm target/wasm32-unknown-unknown/release/k1_sim_wasm.wasm
wasm-bindgen --target nodejs --out-dir server/wasm target/wasm32-unknown-unknown/release/k1_sim_wasm.wasm
mv server/wasm/k1_sim_wasm.js server/wasm/k1_sim_wasm.cjs
echo "wasm ready"
