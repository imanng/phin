#!/usr/bin/env bash
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="$ROOT/build/PhinM0Spike.app/Contents/MacOS/PhinM0Spike"
EVIDENCE="$ROOT/../../docs/features/261212-claude-code-first/evidence/m0"
EVIDENCE="$(cd "$EVIDENCE" && pwd)"
LOG="$EVIDENCE/long-password-delay-test.jsonl"
SUMMARY="$EVIDENCE/long-password-delay-summary.txt"
RESTORE_SECONDS=300

printf '%s\n' 'Phin M0 long-password-delay fallback test'
printf '%s\n' 'This temporarily changes the automatic screen-lock password delay to 3600 seconds,'
printf '%s\n' 'verifies that lid-closed mode refuses to start without private self-lock, then restores 300 seconds.'
printf '%s\n' 'sysadminctl will prompt for your password twice. Nothing is echoed or stored by this script.'
printf 'Type yes to continue: '
read -r reply || exit 1
[[ "$reply" == yes ]] || exit 1

before="$(sysadminctl -screenLock status 2>&1 | tr '\n' ' ')"
printf 'Before: %s\n' "$before"
printf '%s\n' 'Enter password to set the one-hour test delay.'
if ! sysadminctl -screenLock 3600 -password -; then
  echo 'Could not set test delay; aborting without monitor test.' | tee "$SUMMARY"
  exit 1
fi
during="$(sysadminctl -screenLock status 2>&1 | tr '\n' ' ')"
printf 'During: %s\n' "$during"

rm -f "$LOG" "$LOG.stdout"
"$APP" run-closed-lid-test --duration 15 --no-self-lock --log "$LOG" >"$LOG.stdout" 2>&1
monitor_rc=$?

printf '%s\n' 'Enter password again to restore the original 300-second delay.'
restore_ok=no
if sysadminctl -screenLock "$RESTORE_SECONDS" -password -; then
  restore_ok=yes
else
  printf '%s\n' 'WARNING: restore failed. Run: sysadminctl -screenLock 300 -password -'
fi
after="$(sysadminctl -screenLock status 2>&1 | tr '\n' ' ')"
now_disabled="$(pmset -g 2>/dev/null | awk '$1 ~ /^(SleepDisabled|disablesleep)$/ {print $2; found=1} END {if (!found) print 0}')"
reason="$(python3 - <<PY 2>/dev/null
import json
p='$LOG'
try:
  for line in open(p):
    e=json.loads(line)
    if e.get('event')=='monitor_abort':
      print(e.get('reason','')); break
except Exception: pass
PY
)"
pass=no
if [[ "$monitor_rc" != 0 && "$now_disabled" == 0 && "$reason" == *'does not require an immediate password'* && "$restore_ok" == yes ]]; then pass=yes; fi
{
  echo "tested_at: $(date -u +'%Y-%m-%dT%H:%M:%SZ')"
  echo "before: $before"
  echo "during: $during"
  echo "monitor_exit_code: $monitor_rc"
  echo "monitor_abort_reason: $reason"
  echo "disablesleep_after_test: $now_disabled"
  echo "restore_ok: $restore_ok"
  echo "after: $after"
  echo "pass: $pass"
} | tee "$SUMMARY"
[[ "$pass" == yes ]]
