#!/usr/bin/env sh
# Builds the Rust core to WebAssembly and puts it in the extension folder (macOS / Linux).
set -e
cd "$(dirname "$0")"

command -v cargo >/dev/null 2>&1 || { echo "Rust is not installed yet. Install it from https://rustup.rs then run this again."; exit 1; }

rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown --manifest-path page-insights-core/Cargo.toml
cp page-insights-core/target/wasm32-unknown-unknown/release/page_insights_core.wasm extension/page_insights.wasm

echo
echo "Built! In Chrome open chrome://extensions, turn on Developer mode,"
echo "click 'Load unpacked' and choose the 'extension' folder."
