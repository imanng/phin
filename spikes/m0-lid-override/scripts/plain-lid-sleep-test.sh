#!/bin/bash
set -euo pipefail
mode="${1:-lid}"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SPIKE_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
REPO_ROOT="$(cd "$SPIKE_ROOT/../.." && pwd)"
EV="$REPO_ROOT/docs/features/261212-claude-code-first/evidence/m0"
APP="$SPIKE_ROOT/build/PhinM0Spike.app/Contents/MacOS/PhinM0Spike"
mkdir -p "$EV"
case "$mode" in
  lid)
    name="plain-lid-close-sleep-observe"
    action="CLOSE THE LID NOW"
    after="Keep it closed for about 30 seconds, then open it and unlock if asked."
    ;;
  apple)
    name="apple-menu-sleep-observe"
    action="CHOOSE APPLE MENU > SLEEP NOW"
    after="Wait about 15 seconds, press a key or open/click to wake, then unlock if asked."
    ;;
  *) echo "usage: $0 lid|apple" >&2; exit 2;;
esac
LOG="$EV/$name.jsonl"
CAFFEINE_KILLS="$EV/$name-caffeinate-kills.txt"
rm -f "$LOG" "$EV/$name.stdout" "$CAFFEINE_KILLS"
watchdog_pid=""
if [[ "$mode" == lid ]]; then
  (
    while true; do
      for cpid in $(pgrep -f '^/usr/bin/caffeinate' 2>/dev/null || true); do
        if kill "$cpid" 2>/dev/null; then
          printf '%s killed %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$cpid" >> "$CAFFEINE_KILLS"
        fi
      done
      sleep 0.25
    done
  ) &
  watchdog_pid=$!
  trap 'kill "$watchdog_pid" 2>/dev/null || true' EXIT
  echo "Temporary caffeinate watchdog enabled for this 90-second baseline test."
fi
echo "M0 real-sleep detection test: $mode"
echo "A monitor with no power override is already starting."
echo "When the countdown reaches zero: $action"
echo "After that: $after"
echo
"$APP" observe --duration 90 --log "$LOG" >"$EV/$name.stdout" 2>&1 &
pid=$!
echo "observe_pid=$pid"
for n in 10 9 8 7 6 5 4 3 2 1; do
  echo "$n"
  sleep 1
done
echo "===== $action ====="
osascript -e "display notification \"$action\" with title \"M0 hardware test\"" >/dev/null 2>&1 || true
(say "${action,,}" >/dev/null 2>&1 || true) &
wait "$pid" || true
if [[ -n "$watchdog_pid" ]]; then
  kill "$watchdog_pid" 2>/dev/null || true
  watchdog_pid=""
fi
if [[ -f "$CAFFEINE_KILLS" ]]; then
  echo "caffeinate processes killed during test:"
  cat "$CAFFEINE_KILLS"
fi
python3 "$SPIKE_ROOT/scripts/analyze-m0-log.py" "$LOG" "$EV/${name%-observe}-analysis.json" "$EV/${name%-observe}-analysis.txt"
echo
echo "===== analysis ====="
cat "$EV/${name%-observe}-analysis.txt"
echo
echo "Done. You can return to the agent chat."
