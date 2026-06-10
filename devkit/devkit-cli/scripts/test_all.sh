#!/usr/bin/env bash
# test_all.sh – run every test suite
set -e
REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
FAILED=0

echo "══════════════════════════════════════"
echo " Python tests"
echo "══════════════════════════════════════"
(cd "$REPO_ROOT/python" && pip install -e .[dev] -q && pytest -q) || FAILED=1

echo ""
echo "══════════════════════════════════════"
echo " Rust tests"
echo "══════════════════════════════════════"
(cd "$REPO_ROOT/rust" && cargo test --quiet) || FAILED=1

echo ""
echo "══════════════════════════════════════"
echo " Go tests"
echo "══════════════════════════════════════"
(cd "$REPO_ROOT/go" && go test ./... -cover) || FAILED=1

echo ""
if [ "$FAILED" -eq 0 ]; then
    echo "✅ All test suites passed."
else
    echo "❌ One or more test suites failed."
    exit 1
fi
