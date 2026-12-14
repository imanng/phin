#!/bin/bash
set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SPIKE_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
REPO_ROOT="$(cd "$SPIKE_ROOT/../.." && pwd)"
EV="$REPO_ROOT/docs/features/261212-claude-code-first/evidence/m0"
APP="$SPIKE_ROOT/build/PhinM0Spike.app/Contents/MacOS/PhinM0Spike"
LOG="$EV/closed-lid-battery-controlled.jsonl"
CAFFEINE_KILLS="$EV/closed-lid-battery-controlled-caffeinate-kills.txt"
mkdir -p "$EV"
rm -f "$LOG" "$CAFFEINE_KILLS" "$EV/closed-lid-battery-controlled.stdout"

echo "M0 controlled closed-lid acceptance test"
echo "Requirements: Battery Power, no external display, lid initially open."
"$APP" facts | tee "$EV/controlled-preflight-facts.json"
python3 - "$EV/controlled-preflight-facts.json" <<'PY'
import json,sys
j=json.load(open(sys.argv[1]))['facts']
errors=[]
if j['power'].get('providing_source')!='Battery Power': errors.append('not on Battery Power')
if j['displays'].get('external')!=0: errors.append('external display connected')
if j['lid_closed'] is not False: errors.append('lid is not initially open')
if errors:
 print('preflight failed: '+'; '.join(errors), file=sys.stderr)
 raise SystemExit(1)
PY
pmset -g assertions | tee "$EV/pmset-assertions-before-controlled-run.txt"
echo
echo "A temporary watchdog will suppress Orca-spawned caffeinate only during post-release sleep observation."
echo "The monitor runs 31 minutes. Because closing takes a few seconds, that gives more than 30 minutes closed."
echo "After release, it observes for two more minutes while still closed."
echo "TOTAL TIME TO KEEP THE LID CLOSED: about 33 minutes."
echo "Close fully at zero; do not open until about 33 minutes have passed."
echo
(
  # caffeinate -s is documented as AC-only and caffeinate itself does not prevent the
  # built-in display from turning off. Leave it alone while the override is active;
  # suppress it only for the post-release sleep-observation window.
  sleep 1855
  while true; do
    for cpid in $(pgrep -f '^/usr/bin/caffeinate' 2>/dev/null || true); do
      if kill "$cpid" 2>/dev/null; then
        printf '%s killed %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$cpid" >> "$CAFFEINE_KILLS"
      fi
    done
    sleep 0.5
  done
) &
watchdog_pid=$!
trap 'kill "$watchdog_pid" 2>/dev/null || true' EXIT
"$APP" run-closed-lid-test --duration 1860 --post-release-observe 120 --log "$LOG" >"$EV/closed-lid-battery-controlled.stdout" 2>&1 &
pid=$!
echo "monitor_pid=$pid"
for n in 10 9 8 7 6 5 4 3 2 1; do
  echo "$n"
  sleep 1
done
echo "===== CLOSE THE LID NOW; KEEP IT CLOSED ABOUT 33 MINUTES ====="
osascript -e 'display notification "Close the lid now; keep it closed about 33 minutes" with title "M0 controlled test"' >/dev/null 2>&1 || true
(say "Close the lid now. Keep it closed for thirty three minutes." >/dev/null 2>&1 || true) &
set +e
wait "$pid"
rc=$?
set -e
kill "$watchdog_pid" 2>/dev/null || true
watchdog_pid=""
python3 "$SPIKE_ROOT/scripts/analyze-m0-log.py" "$LOG" "$EV/closed-lid-battery-controlled-analysis.json" "$EV/closed-lid-battery-controlled-analysis.txt"
pmset -g assertions > "$EV/pmset-assertions-after-controlled-run.txt" 2>&1
pmset -g log 2>/dev/null | tail -n 700 > "$EV/pmset-log-controlled-run-tail.txt"
{
 echo "monitor_exit_code: $rc"
 echo "caffeinate_kills:"
 cat "$CAFFEINE_KILLS" 2>/dev/null || echo none
 echo
 echo "analysis:"
 cat "$EV/closed-lid-battery-controlled-analysis.txt"
} | tee "$EV/closed-lid-battery-controlled-summary.txt"
echo
echo "Done. You can return to the agent chat."
exit "$rc"
