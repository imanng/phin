# Agent notes

## Git workflow

- The user prefers pushing directly to `main` rather than opening pull requests for this repository.
- If a pull request branch is needed, use a conventional branch prefix: `feat/...`, `chore/...`, or `fix/...`.

## Verification

Run these checks before considering production scaffold changes complete:

```bash
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --workspace
scripts/generate-xcode-project.sh
scripts/test-lid-readiness.sh
scripts/build-macos.sh
```

The Xcode build is unsigned for local development and CI.
