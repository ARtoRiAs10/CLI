#!/usr/bin/env bash
# release.sh – build all three binaries and package a release archive
set -e

if ! command -v python3 &>/dev/null; then echo "python3 not found"; exit 1; fi
if ! command -v cargo &>/dev/null;   then echo "cargo not found";   exit 1; fi
if ! command -v go &>/dev/null;      then echo "go not found";      exit 1; fi

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BIN_DIR="$REPO_ROOT/bin"
mkdir -p "$BIN_DIR"

echo "▶ Building Rust binary…"
(cd "$REPO_ROOT/rust" && cargo build --release)
cp "$REPO_ROOT/rust/target/release/devkit" "$BIN_DIR/devkit-rust"

echo "▶ Building Go binary…"
(cd "$REPO_ROOT/go" && go build -o "$BIN_DIR/devkit-go" .)

echo "▶ Installing Python wheel (editable)…"
(cd "$REPO_ROOT/python" && pip install -e . --quiet)

echo "▶ Packaging archive…"
cd "$REPO_ROOT"
VER=$(date +%Y%m%d-%H%M)
OUT="devkit-cli-$VER.zip"
zip -r "$OUT" . \
    --exclude "*/target/*" \
    --exclude "*/__pycache__/*" \
    --exclude "*.egg-info/*" \
    --exclude "*/bin/*" \
    --exclude ".git/*"
echo "✅ Archive ready: $OUT"
