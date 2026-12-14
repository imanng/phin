# Phin

Phin is a lightweight macOS menu-bar app that keeps a Mac awake for people and AI agents, including a carefully verified lid-closed mode on supported Apple Silicon MacBooks.

The product behavior, architecture, and copy are owned by [the design spec](docs/features/261206-idea-and-design/phin-design-spec.md). The milestone plan is in [PLAN.md](docs/features/261212-claude-code-first/PLAN.md). Phin is MIT-licensed.

## Requirements

- macOS 14 or later on Apple Silicon; development currently uses macOS 27 and Xcode 27.2.
- Rust `1.100.1`, installed through rustup and pinned in [`rust-toolchain.toml`](rust-toolchain.toml).
- XcodeGen `2.49.0`, pinned in [`.xcodegen-version`](.xcodegen-version), downloaded into the ignored `.tools/` directory by `scripts/install-xcodegen.sh`, and verified against SHA-256 `ae5598b33a19ad1e23e775d6648f97375c3529c970905f489358a21055b65e53`.

## One-time setup

```bash
./scripts/install-rustup.sh
export PATH="$HOME/.cargo/bin:$PATH"
./scripts/install-xcodegen.sh
```

The rustup installer does not modify shell startup files. Add the `export` line to your shell profile if you want `cargo` and `rustc` available in every terminal.

## Build and test

Run the Rust tests and build the workspace (`phin-core`, `phin-ipc`, `phin-cli`, and `phin-ffi`):

```bash
cargo test --locked --workspace
cargo build --locked --workspace
```

Generate the UniFFI bindings and build the macOS app, embedded CLI, and helper without code signing:

```bash
./scripts/build-macos.sh
```

The generated project, Swift bindings, and staged CLI are ignored and can be regenerated at any time:

```bash
./scripts/generate-xcode-project.sh
```

The unsigned debug app is written under `.build/DerivedData/Build/Products/Debug/`. The embedded CLI is at `Phin.app/Contents/Helpers/phin`.

While the app is running, the CLI reads the same engine snapshot as the menu over a private per-user Unix socket:

```bash
Phin.app/Contents/Helpers/phin status
Phin.app/Contents/Helpers/phin status --json
Phin.app/Contents/Helpers/phin status --json --watch
Phin.app/Contents/Helpers/phin version
```

The socket is `~/Library/Application Support/Phin/phin.sock` when that path fits the platform limit; otherwise Phin uses a short verified user-owned path under `/tmp`. The socket directory is mode `0700` and the socket is mode `0600`.

For local slice 06 verification, debug builds accept three test-only environment variables: `PHIN_DEBUG_AUTOSTART=1` starts the menu session without a click, `PHIN_SESSION_DURATION_SECONDS=5` shortens it, and `PHIN_FAIL_POWER_ASSERTION=1` injects an assertion failure. None of these hooks exist in release builds.

## Repository layout

- `crates/phin-core`: the platform-independent session engine.
- `crates/phin-ipc`: the JSON-RPC socket server, dispatcher, status model, and client.
- `crates/phin-cli`: the thin blocking `phin` socket client.
- `crates/phin-ffi`: the UniFFI bridge exposed to the macOS host.
- `apps/macos`: the XcodeGen spec and Swift sources for `Phin` and `PhinHelper`.
- `scripts`: pinned tool installation, project generation, and build commands.
- `docs/features`: design, implementation plan, and hardware evidence.
- `spikes`: disposable proof-of-concept code; production code must not depend on it.

## Bundle identifiers

These identifiers use the `dev.anng.phin` namespace. Slice 20 validates final signing and release settings.

| Item | Identifier |
|---|---|
| App | `dev.anng.phin` |
| Helper daemon label | `dev.anng.phin.helper` |

## Localization

User-facing app strings live in `apps/macos/Phin/Resources/Localizable.xcstrings`. English is the source language; Vietnamese is required for 1.0. Do not add user-facing strings as unlocalized literals.

## CI

`.github/workflows/ci.yml` runs on macOS Apple Silicon runners for every pull request:

1. rustup setup, Rust formatting, Clippy, tests, and a locked workspace build;
2. pinned XcodeGen setup, project generation, and an unsigned arm64 Xcode build.
