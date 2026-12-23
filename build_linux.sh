#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
mkdir -p "$ROOT/dist"
cd "$ROOT/native"
cargo build --release --bin RefrakusLauncher
cp "$ROOT/native/target/release/RefrakusLauncher" "$ROOT/dist/RefrakusLauncher-linux-x86_64"
chmod +x "$ROOT/dist/RefrakusLauncher-linux-x86_64"
echo "Built: $ROOT/dist/RefrakusLauncher-linux-x86_64"
