#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="/opt/node/bin:$HOME/.cargo/bin:$PATH"
if [ ! -f server/wasm/k1_sim_wasm.js ] || [ ! -f client/dist/index.html ]; then
  bash scripts/build-wasm.sh
  npm --prefix client install
  npm --prefix client run build
fi
npm --prefix server install
node server/index.js
