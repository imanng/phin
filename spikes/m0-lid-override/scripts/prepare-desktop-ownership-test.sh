#!/usr/bin/env bash
set -euo pipefail
mode="${1:-}"
[[ "$mode" == switch || "$mode" == logout ]] || { echo 'usage: prepare-desktop-ownership-test.sh switch|logout' >&2; exit 2; }
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="$ROOT/build/PhinM0Spike.app/Contents/MacOS/PhinM0Spike"
EVIDENCE="$(cd "$ROOT/../../docs/features/261212-claude-code-first/evidence/m0" && pwd)"
LOG="$EVIDENCE/desktop-$mode-drill.jsonl"
ARM="$EVIDENCE/desktop-$mode-armed.txt"
rm -f "$LOG" "$LOG.stdout"
"$APP" run-closed-lid-test --duration 600 --no-release --log "$LOG" >"$LOG.stdout" 2>&1 &
pid=$!
for _ in $(seq 1 30); do grep -q '"event":"override_acquire_result"' "$LOG" 2>/dev/null && break; sleep .2; done
if ! grep -q '"event":"override_acquire_result"' "$LOG"; then
  echo 'override did not acquire; aborting' >&2
  kill "$pid" 2>/dev/null || true
  exit 1
fi
cat >"$ARM" <<EOF
mode: $mode
armed_at: $(date -u +'%Y-%m-%dT%H:%M:%SZ')
armed_local: $(date +'%Y-%m-%d %H:%M:%S')
pid: $pid
EOF
echo "armed pid $pid; evidence $LOG"
if [[ "$mode" == switch ]]; then
  cat <<'EOF'
Fast user switch now to a different local user, remain there at least 15 seconds, then switch back.
Do NOT log out the original user. After returning, run:
  spikes/m0-lid-override/scripts/verify-desktop-ownership-test.sh switch
EOF
else
  cat <<'EOF'
Save work, then log out this account. After logging back in, run:
  spikes/m0-lid-override/scripts/verify-desktop-ownership-test.sh logout
EOF
fi
