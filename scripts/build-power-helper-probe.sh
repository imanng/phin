#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CONFIGURATION="${CONFIGURATION:-Debug}"
SOURCE_APP="${PHIN_SOURCE_APP:-$ROOT/.build/DerivedData/Build/Products/$CONFIGURATION/Phin.app}"
PROBE_APP="${PHIN_PROBE_APP:-/tmp/PhinSlice11Probe.app}"

if [[ ! -d "$SOURCE_APP" ]]; then
  echo "error: source app not found at $SOURCE_APP" >&2
  exit 1
fi
if [[ -z "${SIGNING_IDENTITY:-}" ]]; then
  SIGNING_IDENTITY="$(security find-identity -v -p codesigning 2>/dev/null | sed -n 's/.*"\(Apple Development: .*\)"$/\1/p' | head -n 1)"
fi
if [[ -z "$SIGNING_IDENTITY" ]]; then
  echo "error: no Apple Development codesigning identity found; set SIGNING_IDENTITY" >&2
  exit 1
fi

rm -rf "$PROBE_APP"
ditto "$SOURCE_APP" "$PROBE_APP"

SDK_PATH="$(xcrun --show-sdk-path)"
PROBE_MAIN_DIR="/tmp/phin-power-helper-probe-main"
mkdir -p "$PROBE_MAIN_DIR"
PROBE_MAIN="$PROBE_MAIN_DIR/main.swift"
cp "$ROOT/scripts/power-helper-probe.swift" "$PROBE_MAIN"

swiftc \
  -sdk "$SDK_PATH" \
  -target arm64-apple-macosx14.0 \
  -swift-version 6 \
  -O \
  "$ROOT/apps/macos/SharedPowerHelper/PowerHelperConstants.swift" \
  "$ROOT/apps/macos/SharedPowerHelper/PowerHelperProtocol.swift" \
  "$ROOT/apps/macos/SharedPowerHelper/CodeSigning.swift" \
  "$ROOT/apps/macos/Phin/PowerHelperClient.swift" \
  "$ROOT/apps/macos/Phin/PowerHelperCoordinator.swift" \
  "$ROOT/apps/macos/PhinHelper/PowerSettings.swift" \
  "$ROOT/apps/macos/PhinHelper/JournalStore.swift" \
  "$ROOT/apps/macos/PhinHelper/PowerControl.swift" \
  "$ROOT/scripts/power-helper-journal-tests.swift" \
  "$ROOT/scripts/power-helper-parser-tests.swift" \
  "$PROBE_MAIN" \
  -framework Foundation \
  -framework Security \
  -framework ServiceManagement \
  -o "$PROBE_APP/Contents/MacOS/Phin"

codesign --force --sign "$SIGNING_IDENTITY" --identifier "dev.anng.phin" --timestamp=none \
  "$PROBE_APP/Contents/MacOS/Phin"

cp "$PROBE_APP/Contents/MacOS/Phin" "$PROBE_APP/Contents/MacOS/PhinPowerHelperBadClient"
codesign --force --sign "$SIGNING_IDENTITY" --identifier "dev.anng.phin.badclient" --timestamp=none \
  "$PROBE_APP/Contents/MacOS/PhinPowerHelperBadClient"

PHIN_APP_PATH="$PROBE_APP" SIGNING_IDENTITY="$SIGNING_IDENTITY" "$ROOT/scripts/sign-macos-development.sh" >/dev/null
codesign --verify --strict --verbose=2 "$PROBE_APP" >/dev/null

printf 'Built signed probe app at %s\n' "$PROBE_APP"
