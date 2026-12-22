#!/usr/bin/env bash
# The six read-only commands shown in m01-02-agy-terminal-hello.termctrl, in the same order.
set -euo pipefail

echo '$ uname -sm'
uname -sm

echo ""
echo '$ agy --version'
agy --version

echo ""
echo '$ agy agents --help'
agy agents --help

echo ""
echo '$ agy models --help'
agy models --help

echo ""
echo '$ apr --version'
apr --version

echo ""
echo '$ apr list --help | head -n 4'
help_text="$(apr list --help)"
printf '%s\n' "$help_text" | sed -n '1,4p'
