#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CONFIGURATION="${CONFIGURATION:-Debug}"
export CONFIGURATION
"$ROOT/scripts/generate-xcode-project.sh"
xcodebuild \
  -project "$ROOT/apps/macos/Phin.xcodeproj" \
  -scheme Phin \
  -configuration "$CONFIGURATION" \
  -destination 'platform=macOS,arch=arm64' \
  -derivedDataPath "$ROOT/.build/DerivedData" \
  CODE_SIGNING_ALLOWED=NO \
  build
printf 'Built Phin (%s). Products are under %s\n' "$CONFIGURATION" "$ROOT/.build/DerivedData/Build/Products/$CONFIGURATION"
