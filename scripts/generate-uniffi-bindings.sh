#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CONFIGURATION="${1:-${CONFIGURATION:-Debug}}"
case "$CONFIGURATION" in
  Debug|debug)
    PROFILE_DIR="debug"
    ;;
  Release|release)
    PROFILE_DIR="release"
    ;;
  *)
    echo "error: unknown build configuration '$CONFIGURATION'" >&2
    exit 1
    ;;
esac

if [[ -x "$HOME/.cargo/bin/cargo" ]]; then
  CARGO="$HOME/.cargo/bin/cargo"
else
  CARGO="$(command -v cargo)"
fi

(
  cd "$ROOT"
  if [[ "$PROFILE_DIR" == "release" ]]; then
    "$CARGO" build --locked -p phin-ffi -p phin-cli --release
  else
    "$CARGO" build --locked -p phin-ffi -p phin-cli
  fi
)

tmp="$(mktemp -d /tmp/phin-uniffi.XXXXXX)"
trap 'rm -rf "$tmp"' EXIT
(
  cd "$ROOT"
  "$CARGO" run --locked -q -p phin-ffi --bin phin-uniffi-bindgen -- \
    generate src:phin-ffi --language swift --out-dir "$tmp"
)

OUT="$ROOT/apps/macos/Generated/UniFFI"
mkdir -p "$OUT/include" "$ROOT/apps/macos/Generated/bin"
cp "$tmp/phin_ffi.swift" "$OUT/phin_ffi.swift"
cp "$tmp/phin_ffiFFI.h" "$OUT/include/phin_ffiFFI.h"
cp "$tmp/phin_ffiFFI.modulemap" "$OUT/include/module.modulemap"
cp "$ROOT/target/$PROFILE_DIR/phin" "$ROOT/apps/macos/Generated/bin/phin"
chmod +x "$ROOT/apps/macos/Generated/bin/phin"
printf 'Generated UniFFI bindings in %s and staged the %s CLI\n' "$OUT" "$PROFILE_DIR"
