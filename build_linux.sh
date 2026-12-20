#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
mkdir -p "$ROOT/dist"
cd "$ROOT/native"
cargo build --release --bin GTA6Launcher
cp "$ROOT/native/target/release/GTA6Launcher" "$ROOT/dist/GTA6Launcher-linux-x86_64"
chmod +x "$ROOT/dist/GTA6Launcher-linux-x86_64"
echo "Built: $ROOT/dist/GTA6Launcher-linux-x86_64"
