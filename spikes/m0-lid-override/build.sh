#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")" && pwd)"
BUILD_DIR="$ROOT/build"
GENERATED_DIR="$BUILD_DIR/generated"
APP_DIR="$BUILD_DIR/PhinM0Spike.app"
CONTENTS_DIR="$APP_DIR/Contents"
MACOS_DIR="$CONTENTS_DIR/MacOS"
DAEMONS_DIR="$CONTENTS_DIR/Library/LaunchDaemons"
APP_ID="com.github.imanng.phin.m0spike"
HELPER_ID="com.github.imanng.phin.m0spike.helper"
BAD_CLIENT_ID="com.github.imanng.phin.m0spike.badclient"
TARGET="arm64-apple-macosx14.0"

if [[ -z "${SIGNING_IDENTITY:-}" ]]; then
  SIGNING_IDENTITY="$(security find-identity -v -p codesigning 2>/dev/null | sed -n 's/.*"\(Apple Development: .*\)"$/\1/p' | head -n 1)"
fi
if [[ -z "$SIGNING_IDENTITY" ]]; then
  echo "error: no Apple Development codesigning identity found; set SIGNING_IDENTITY" >&2
  exit 1
fi

if [[ -z "${TEAM_ID:-}" ]]; then
  TEAM_ID="$(security find-certificate -c "$SIGNING_IDENTITY" -p 2>/dev/null \
    | openssl x509 -noout -subject -nameopt multiline 2>/dev/null \
    | awk '/organizationalUnitName/ { print $3; exit }')"
fi
if [[ -z "$TEAM_ID" ]]; then
  echo "error: could not determine Team ID from $SIGNING_IDENTITY; set TEAM_ID" >&2
  exit 1
fi

echo "identity: $SIGNING_IDENTITY"
echo "team id: $TEAM_ID"

rm -rf "$APP_DIR" "$GENERATED_DIR"
mkdir -p "$MACOS_DIR" "$DAEMONS_DIR" "$GENERATED_DIR" "$BUILD_DIR/evidence"

cat > "$GENERATED_DIR/Signing.swift" <<SWIFT
enum PhinM0Signing {
    static let clientRequirement = "identifier \\"$APP_ID\\" and anchor apple generic and certificate leaf[subject.OU] = \\"$TEAM_ID\\""
}
SWIFT

SDK_PATH="$(xcrun --show-sdk-path)"
COMMON_FLAGS=(-sdk "$SDK_PATH" -target "$TARGET" -O)
SHARED_SOURCES=(
  "$ROOT/Sources/Shared/Constants.swift"
  "$ROOT/Sources/Shared/Protocol.swift"
  "$ROOT/Sources/Shared/PowerSettings.swift"
  "$ROOT/Sources/Shared/JournalStore.swift"
  "$ROOT/Sources/Shared/LowPowerModeController.swift"
)

echo "compiling app"
swiftc "${COMMON_FLAGS[@]}" \
  "${SHARED_SOURCES[@]}" \
  "$ROOT/Sources/App/HelperClient.swift" \
  "$ROOT/Sources/App/JournalTests.swift" \
  "$ROOT/Sources/App/PowerParserTests.swift" \
  "$ROOT/Sources/App/Monitor.swift" \
  "$ROOT/Sources/App/main.swift" \
  -framework ServiceManagement \
  -framework IOKit \
  -framework CoreGraphics \
  -framework SystemConfiguration \
  -o "$MACOS_DIR/PhinM0Spike"

echo "compiling helper"
swiftc "${COMMON_FLAGS[@]}" \
  "${SHARED_SOURCES[@]}" \
  "$GENERATED_DIR/Signing.swift" \
  "$ROOT/Sources/Helper/main.swift" \
  -framework SystemConfiguration \
  -o "$MACOS_DIR/PhinM0Helper"

echo "compiling bad-client probe"
swiftc "${COMMON_FLAGS[@]}" \
  "${SHARED_SOURCES[@]}" \
  "$ROOT/Sources/BadClient/main.swift" \
  -o "$MACOS_DIR/PhinM0BadClient"

cp "$ROOT/Resources/Info.plist" "$CONTENTS_DIR/Info.plist"
cp "$ROOT/Resources/com.github.imanng.phin.m0spike.helper.plist" "$DAEMONS_DIR/$HELPER_ID.plist"
plutil -lint "$CONTENTS_DIR/Info.plist" >/dev/null
plutil -lint "$DAEMONS_DIR/$HELPER_ID.plist" >/dev/null

echo "signing helper, bad-client probe, and app"
codesign --force --sign "$SIGNING_IDENTITY" --identifier "$HELPER_ID" --timestamp=none "$MACOS_DIR/PhinM0Helper"
codesign --force --sign "$SIGNING_IDENTITY" --identifier "$BAD_CLIENT_ID" --timestamp=none "$MACOS_DIR/PhinM0BadClient"
codesign --force --sign "$SIGNING_IDENTITY" --identifier "$APP_ID" --timestamp=none "$APP_DIR"

codesign --verify --strict --verbose=2 "$MACOS_DIR/PhinM0Helper" 2> "$BUILD_DIR/evidence/codesign-helper.txt"
codesign --verify --strict --verbose=2 "$MACOS_DIR/PhinM0BadClient" 2> "$BUILD_DIR/evidence/codesign-badclient.txt"
codesign --verify --strict --verbose=2 "$APP_DIR" 2> "$BUILD_DIR/evidence/codesign-app.txt"
codesign -dvvv "$MACOS_DIR/PhinM0Helper" > "$BUILD_DIR/evidence/codesign-helper-details.txt" 2>&1
codesign -dvvv "$APP_DIR" > "$BUILD_DIR/evidence/codesign-app-details.txt" 2>&1
codesign -d -r- "$APP_DIR" > "$BUILD_DIR/evidence/codesign-app-requirements.txt" 2>&1 || true

echo "running non-mutating smoke checks"
"$MACOS_DIR/PhinM0Spike" bundleinfo > "$BUILD_DIR/evidence/bundleinfo.json"
"$MACOS_DIR/PhinM0Spike" pmset-read > "$BUILD_DIR/evidence/pmset-read.json"
"$MACOS_DIR/PhinM0Spike" facts > "$BUILD_DIR/evidence/facts.json"
"$MACOS_DIR/PhinM0Spike" test-journal > "$BUILD_DIR/evidence/test-journal.json"
"$MACOS_DIR/PhinM0Spike" test-power-parser > "$BUILD_DIR/evidence/test-power-parser.json"
"$MACOS_DIR/PhinM0Spike" service-status > "$BUILD_DIR/evidence/service-status-before-registration.json"

printf '\nBuilt %s\n' "$APP_DIR"
printf 'Evidence written under %s\n' "$BUILD_DIR/evidence"
printf 'Next human-gated step: %s register --open-settings\n' "$MACOS_DIR/PhinM0Spike"
