#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TOOLCHAIN="$(sed -n 's/^channel = "\([^"]*\)"$/\1/p' "$ROOT/rust-toolchain.toml" | head -n 1)"
if [[ -z "$TOOLCHAIN" ]]; then
  echo "error: could not read toolchain channel from $ROOT/rust-toolchain.toml" >&2
  exit 1
fi

if [[ -x "$HOME/.cargo/bin/rustup" ]]; then
  RUSTUP="$HOME/.cargo/bin/rustup"
else
  install_dir="$(mktemp -d /tmp/phin-rustup.XXXXXX)"
  trap 'rm -rf "$install_dir"' EXIT
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs -o "$install_dir/rustup-init.sh"
  sh "$install_dir/rustup-init.sh" -y --no-modify-path --profile minimal --default-toolchain "$TOOLCHAIN"
  RUSTUP="$HOME/.cargo/bin/rustup"
fi

"$RUSTUP" toolchain install "$TOOLCHAIN" --profile minimal
"$RUSTUP" component add --toolchain "$TOOLCHAIN" rustfmt clippy
"$RUSTUP" target add --toolchain "$TOOLCHAIN" aarch64-apple-darwin
"$RUSTUP" run "$TOOLCHAIN" rustc --version
printf 'Add Cargo to PATH with: export PATH="$HOME/.cargo/bin:$PATH"\n'
