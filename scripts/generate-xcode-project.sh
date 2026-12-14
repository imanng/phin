#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
"$ROOT/scripts/install-xcodegen.sh" >/dev/null
"$ROOT/scripts/generate-uniffi-bindings.sh" "${CONFIGURATION:-Debug}"
(
  cd "$ROOT/apps/macos"
  "$ROOT/.tools/xcodegen/current/bin/xcodegen" generate
)
printf 'Generated %s\n' "$ROOT/apps/macos/Phin.xcodeproj"
