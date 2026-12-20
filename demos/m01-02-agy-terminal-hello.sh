#!/usr/bin/env bash
set -euo pipefail

echo "$ agy --version"
agy --version

echo ""
echo "$ agy agents --help | head -n 12"
agy agents --help 2>&1 | head -n 12 || true

echo ""
echo "$ apr --version"
apr --version
