#!/bin/bash
set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SPIKE_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
REPO_ROOT="$(cd "$SPIKE_ROOT/../.." && pwd)"
EV="$REPO_ROOT/docs/features/261212-claude-code-first/evidence/m0"
APP="$SPIKE_ROOT/build/PhinM0Spike.app/Contents/MacOS/PhinM0Spike"
LOG="$EV/lock-confirmation-failure-drill.jsonl"
KILLS="$EV/lock-confirmation-failure-caffeinate-kills.txt"
STATUS="$EV/lock-confirmation-failure-helper-status.json"
ANALYSIS="$EV/lock-confirmation-failure-analysis.json"
SUMMARY="$EV/lock-confirmation-failure-summary.txt"
mkdir -p "$EV"
rm -f "$LOG" "$KILLS" "$STATUS" "$ANALYSIS" "$SUMMARY" "$EV/lock-confirmation-failure.stdout"

echo "M0 self-lock confirmation failure drill"
echo "This test still calls the real private lock API, but deliberately treats confirmation as failed."
echo "Expected: lock -> release override -> Mac sleeps while closed -> password on reopen."
"$APP" facts | tee "$EV/lock-confirmation-failure-preflight-facts.json"
python3 - "$EV/lock-confirmation-failure-preflight-facts.json" <<'PY'
import json,sys
j=json.load(open(sys.argv[1]))['facts']
errors=[]
if j['displays'].get('external')!=0: errors.append('external display connected')
if j['lid_closed'] is not False: errors.append('lid is not initially open')
if errors:
 print('preflight failed: '+'; '.join(errors), file=sys.stderr)
 raise SystemExit(1)
PY
pmset -g assertions | tee "$EV/pmset-assertions-before-lock-failure.txt"

(
  triggered=0
  for _ in $(seq 1 900); do
    if [[ -f "$LOG" ]] && grep -q 'self-lock confirmation failed' "$LOG" 2>/dev/null; then
      triggered=1
      break
    fi
    sleep 0.2
  done
  if [[ "$triggered" == 1 ]]; then
    printf '%s release detected; starting post-release caffeinate suppression\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" >> "$KILLS"
    end=$((SECONDS + 180))
    while (( SECONDS < end )); do
      for cpid in $(pgrep -f '^/usr/bin/caffeinate' 2>/dev/null || true); do
        if kill "$cpid" 2>/dev/null; then
          printf '%s killed %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$cpid" >> "$KILLS"
        fi
      done
      sleep 0.5
    done
  fi
) &
watchdog_pid=$!
trap 'kill "$watchdog_pid" 2>/dev/null || true' EXIT

"$APP" run-closed-lid-test --duration 30 --post-release-observe 90 --simulate-lock-confirmation-failure --log "$LOG" >"$EV/lock-confirmation-failure.stdout" 2>&1 &
pid=$!
echo "monitor_pid=$pid"
for n in 5 4 3 2 1; do
  echo "$n"
  sleep 1
done
echo "===== CLOSE THE LID NOW; KEEP IT CLOSED FOR TWO MINUTES ====="
osascript -e 'display notification "Close the lid now; keep it closed for two minutes" with title "M0 lock failure drill"' >/dev/null 2>&1 || true
(say "Close the lid now. Keep it closed for two minutes. You will need your password when you reopen." >/dev/null 2>&1 || true) &
set +e
wait "$pid"
monitor_rc=$?
set -e
kill "$watchdog_pid" 2>/dev/null || true
trap - EXIT
"$APP" helper-status > "$STATUS" 2>&1 || true
pmset -g assertions > "$EV/pmset-assertions-after-lock-failure.txt" 2>&1 || true
pmset -g log 2>/dev/null | tail -n 500 > "$EV/pmset-log-lock-failure-tail.txt" || true
set +e
python3 "$SPIKE_ROOT/scripts/analyze-lock-failure-drill.py" "$LOG" "$STATUS" "$ANALYSIS" "$EV/pmset-log-lock-failure-tail.txt" > "$EV/lock-confirmation-failure-analysis-print.json" 2>&1
analyzer_rc=$?
set -e
python3 - "$ANALYSIS" "$monitor_rc" <<'PY' | tee "$SUMMARY"
import json,sys
try:
 d=json.load(open(sys.argv[1]))
except Exception:
 d={'pass': False, 'checks': {}}
print('pass:', d.get('pass'))
print('monitor_exit_code:', sys.argv[2])
for k,v in sorted((d.get('checks') or {}).items()):
 print(f'{k}: {v}')
print('seconds_lid_close_to_release:', d.get('seconds_lid_close_to_release'))
print('seconds_release_to_sleep_notification:', d.get('seconds_release_to_sleep_notification'))
print('max_wall_gap_after_release_seconds:', d.get('max_wall_gap_after_release_seconds'))
print('clock_offset_delta_after_release_seconds:', d.get('clock_offset_delta_after_release_seconds'))
print('power_notifications_after_release:', d.get('power_notifications_after_release'))
print('final_power:', d.get('final_power'))
print('journal_present:', d.get('journal_present'))
PY
exit "$analyzer_rc"
