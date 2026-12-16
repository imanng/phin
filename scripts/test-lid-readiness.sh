#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TMP="$(mktemp -d /tmp/phin-lid-readiness.XXXXXX)"
trap 'rm -rf "$TMP"' EXIT

cp "$ROOT/scripts/lid-readiness-tests.swift" "$TMP/main.swift"
SDK_PATH="$(xcrun --show-sdk-path)"
ARCH="$(uname -m)"

swiftc \
  -sdk "$SDK_PATH" \
  -target "$ARCH-apple-macosx14.0" \
  -swift-version 6 \
  -o "$TMP/lid-readiness-tests" \
  "$ROOT/apps/macos/Phin/LidReadiness.swift" \
  "$TMP/main.swift"

"$TMP/lid-readiness-tests"
