#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="$(tr -d '[:space:]' < "$ROOT/.xcodegen-version")"
if [[ -z "$VERSION" ]]; then
  echo "error: could not read XcodeGen version from $ROOT/.xcodegen-version" >&2
  exit 1
fi
SHA256="ae5598b33a19ad1e23e775d6648f97375c3529c970905f489358a21055b65e53"
TOOLS_ROOT="$ROOT/.tools/xcodegen"
INSTALL_DIR="$TOOLS_ROOT/$VERSION"
BIN="$INSTALL_DIR/bin/xcodegen"

if [[ -x "$BIN" ]] && "$BIN" --version 2>/dev/null | grep -q "Version: $VERSION"; then
  ln -sfn "$INSTALL_DIR" "$TOOLS_ROOT/current"
  printf 'XcodeGen %s is already installed at %s\n' "$VERSION" "$BIN"
  exit 0
fi

tmp="$(mktemp -d /tmp/phin-xcodegen.XXXXXX)"
trap 'rm -rf "$tmp"' EXIT
zip_file="$tmp/xcodegen.zip"

curl -fL --retry 3 -o "$zip_file" "https://github.com/yonaskolb/XcodeGen/releases/download/$VERSION/xcodegen.zip"
printf '%s  %s\n' "$SHA256" "$zip_file" | shasum -a 256 -c -
unzip -q "$zip_file" -d "$tmp/extracted"

mkdir -p "$TOOLS_ROOT"
rm -rf "$INSTALL_DIR"
mv "$tmp/extracted/xcodegen" "$INSTALL_DIR"
chmod +x "$BIN"
ln -sfn "$INSTALL_DIR" "$TOOLS_ROOT/current"

actual_version="$($BIN --version | sed -n 's/^Version: //p')"
if [[ "$actual_version" != "$VERSION" ]]; then
  printf 'error: installed XcodeGen version %s, expected %s\n' "$actual_version" "$VERSION" >&2
  exit 1
fi
printf 'Installed XcodeGen %s at %s\n' "$VERSION" "$BIN"
