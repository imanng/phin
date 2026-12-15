#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CONFIGURATION="${CONFIGURATION:-Debug}"
APP_PATH="${PHIN_APP_PATH:-$ROOT/.build/DerivedData/Build/Products/$CONFIGURATION/Phin.app}"

if [[ ! -d "$APP_PATH" ]]; then
  echo "error: app bundle not found at $APP_PATH" >&2
  exit 1
fi

if [[ -z "${SIGNING_IDENTITY:-}" ]]; then
  SIGNING_IDENTITY="$(security find-identity -v -p codesigning 2>/dev/null | sed -n 's/.*"\(Apple Development: .*\)"$/\1/p' | head -n 1)"
fi
if [[ -z "$SIGNING_IDENTITY" ]]; then
  echo "error: no Apple Development codesigning identity found; set SIGNING_IDENTITY" >&2
  exit 1
fi

sign_macho() {
  local path="$1"
  local identifier="$2"
  if [[ -f "$path" ]]; then
    codesign --force --sign "$SIGNING_IDENTITY" --identifier "$identifier" --timestamp=none "$path"
  fi
}

sign_macho "$APP_PATH/Contents/MacOS/PhinHelper" "dev.anng.phin.helper"
sign_macho "$APP_PATH/Contents/Helpers/phin" "dev.anng.phin.cli"
sign_macho "$APP_PATH/Contents/MacOS/Phin.debug.dylib" "dev.anng.phin.debugdylib"
sign_macho "$APP_PATH/Contents/MacOS/__preview.dylib" "dev.anng.phin.preview"

codesign --force --sign "$SIGNING_IDENTITY" --identifier "dev.anng.phin" --timestamp=none "$APP_PATH"
codesign --verify --strict --verbose=2 "$APP_PATH" >/dev/null

printf 'Signed %s with %s\n' "$APP_PATH" "$SIGNING_IDENTITY"
