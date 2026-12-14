#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="$ROOT/build/PhinM0Spike.app/Contents/MacOS/PhinM0Spike"
EVIDENCE="$(cd "$ROOT/../../docs/features/261212-claude-code-first/evidence/m0" && pwd)"
LOG="$EVIDENCE/closed-lid-ac.jsonl"
ANJSON="$EVIDENCE/closed-lid-ac-analysis.json"
ANTXT="$EVIDENCE/closed-lid-ac-analysis.txt"
printf '%s\n' 'Phin M0 two-minute AC closed-lid comparison'
printf '%s\n' 'Connect the charger, save work, then type yes. You will close the lid at zero and keep it closed for two minutes.'
printf 'Type yes to start countdown: '
read -r reply
[[ "$reply" == yes ]] || exit 1
if ! pmset -g ps | grep -q 'AC Power'; then
  echo 'Not on AC Power; connect the charger first.' >&2
  exit 1
fi
rm -f "$LOG" "$LOG.stdout"
for n in 5 4 3 2 1; do printf '%s...\n' "$n"; say "$n" 2>/dev/null || true; sleep 1; done
printf '%s\n' 'Close the lid now; reopen after the release announcement.'
say 'Close the lid now' 2>/dev/null || true
"$APP" run-closed-lid-test --duration 135 --log "$LOG" >"$LOG.stdout" 2>&1
rc=$?
say 'The AC comparison is finished. You may open the lid' 2>/dev/null || true
python3 "$ROOT/scripts/analyze-m0-log.py" "$LOG" "$ANJSON" "$ANTXT" || true
{
 echo "command_exit_code: $rc"
 echo "finished_at: $(date -u +'%Y-%m-%dT%H:%M:%SZ')"
} > "$EVIDENCE/ac-comparison-command-summary.txt"
cat "$ANTXT"
exit "$rc"
