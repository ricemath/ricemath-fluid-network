#!/usr/bin/env bash
# Builds the files of the npm package @ricemath/fluid-network in wasm/js/: the release
# wasm32-unknown-unknown module and the licence files. The copied files are git-ignored.
# Run from anywhere: wasm/build-npm.sh
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml
cp target/wasm32-unknown-unknown/release/ricemath_fluid_network_wasm.wasm wasm/js/ricemath_fluid_network_wasm.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
cmp NOTICE wasm/js/NOTICE
echo "npm package files ready in wasm/js/"
