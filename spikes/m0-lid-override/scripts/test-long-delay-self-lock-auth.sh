#!/usr/bin/env bash
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="$ROOT/build/PhinM0Spike.app/Contents/MacOS/PhinM0Spike"
EVIDENCE="$ROOT/../../docs/features/261212-claude-code-first/evidence/m0"
EVIDENCE="$(cd "$EVIDENCE" && pwd)"
LOG="$EVIDENCE/long-delay-self-lock-auth-test.jsonl"
ANALYSIS="$EVIDENCE/long-delay-self-lock-auth-analysis.json"
META="$EVIDENCE/long-delay-self-lock-auth-metadata.json"
SUMMARY="$EVIDENCE/long-delay-self-lock-auth-summary.txt"
PREFLIGHT="$EVIDENCE/long-delay-self-lock-auth-preflight.json"
STDOUT="$EVIDENCE/long-delay-self-lock-auth.stdout"
restore_ok=no
delay_changed=no
before=''
during=''
after=''
auth_answer='not answered'
monitor_rc='not finished'
reopen_detected=1
now_disabled='unknown'

warn_if_unrestored() {
  if [[ "$delay_changed" == yes && "$restore_ok" != yes ]]; then
    printf '\nWARNING: the screen-lock password delay may still be 3600 seconds.\n' >&2
    printf 'Restore it manually with: sysadminctl -screenLock 300 -password -\n' >&2
  fi
}
trap warn_if_unrestored EXIT

printf '%s\n' 'Phin M0 one-hour-delay self-lock authentication test'
printf '%s\n' 'This temporarily sets the normal macOS password delay to 3600 seconds, then uses private self-lock.'
printf '%s\n' 'You will close the lid for about ten seconds, reopen it, and report whether authentication was required.'
printf '%s\n' 'sysadminctl will prompt for your password twice. Nothing is echoed or stored by this script.'
printf 'Type yes to continue: '
read -r reply || exit 1
[[ "$reply" == yes ]] || exit 1

"$APP" facts | tee "$PREFLIGHT"
python3 - "$PREFLIGHT" <<'PY' || exit 1
import json,sys
j=json.load(open(sys.argv[1]))['facts']
errors=[]
if j['displays'].get('external')!=0: errors.append('external display connected')
if j['lid_closed'] is not False: errors.append('lid is not initially open')
if errors:
 print('preflight failed: '+'; '.join(errors), file=sys.stderr)
 raise SystemExit(1)
PY

before="$(sysadminctl -screenLock status 2>&1 | tr '\n' ' ')"
before_seconds="$(printf '%s' "$before" | python3 -c 'import re,sys; m=re.search(r"screenLock delay is (\d+) seconds", sys.stdin.read()); print(m.group(1) if m else "")')"
printf 'Before: %s\n' "$before"
if [[ -z "$before_seconds" ]]; then
  printf '%s\n' 'Could not parse the current screen-lock delay; aborting before changing it.'
  exit 1
fi

printf '%s\n' 'Enter password to set the one-hour test delay.'
if ! sysadminctl -screenLock 3600 -password -; then
  echo 'Could not set test delay; aborting without monitor test.' | tee "$SUMMARY"
  exit 1
fi
delay_changed=yes
during="$(sysadminctl -screenLock status 2>&1 | tr '\n' ' ')"
printf 'During: %s\n' "$during"

rm -f "$LOG" "$STDOUT" "$ANALYSIS" "$SUMMARY"
"$APP" run-closed-lid-test --duration 35 --log "$LOG" >"$STDOUT" 2>&1 &
pid=$!
printf 'monitor_pid=%s\n' "$pid"
for n in 5 4 3 2 1; do
  echo "$n"
  sleep 1
done
printf '%s\n' '===== CLOSE THE LID NOW. COUNT ABOUT TEN SECONDS, THEN REOPEN IT. ====='
osascript -e 'display notification "Close the lid; count about ten seconds, then reopen" with title "M0 authentication test"' >/dev/null 2>&1 || true
(say "Close the lid now. Count ten seconds, then reopen." >/dev/null 2>&1 || true) &

printf '%s\n' 'Waiting for the lid to close and reopen...'
python3 - "$LOG" 90 <<'PY'
import json,sys,time
path=sys.argv[1]; deadline=time.time()+float(sys.argv[2])
close=False
while time.time()<deadline:
 try:
  for line in open(path,errors='replace'):
   try: e=json.loads(line)
   except Exception: continue
   if e.get('event')=='lid_state_changed' and e.get('current') is True: close=True
   if close and e.get('event')=='lid_state_changed' and e.get('current') is False: raise SystemExit(0)
 except FileNotFoundError: pass
 time.sleep(0.5)
raise SystemExit(1)
PY
reopen_detected=$?

printf '%s\n' 'Enter password again to restore the original screen-lock delay.'
if sysadminctl -screenLock "$before_seconds" -password -; then
  restore_ok=yes
else
  printf 'WARNING: restore failed. Run: sysadminctl -screenLock %s -password -\n' "$before_seconds"
fi
after="$(sysadminctl -screenLock status 2>&1 | tr '\n' ' ')"

printf 'Did macOS require password, Touch ID, or other authentication before returning to the desktop? Type yes or no: '
read -r auth_answer || auth_answer='not answered'

wait "$pid"
monitor_rc=$?
now_disabled="$(pmset -g 2>/dev/null | awk '$1 ~ /^(SleepDisabled|disablesleep)$/ {print $2; found=1} END {if (!found) print 0}')"
BEFORE_TEXT="$before" DURING_TEXT="$during" AFTER_TEXT="$after" AUTH_ANSWER="$auth_answer" \
BEFORE_SECONDS="$before_seconds" REOPEN_DETECTED="$reopen_detected" RESTORE_OK="$restore_ok" \
NOW_DISABLED="$now_disabled" MONITOR_RC="$monitor_rc" \
python3 - "$META" <<'PY'
import json,os,sys
meta={
 'before': os.environ.get('BEFORE_TEXT',''),
 'during': os.environ.get('DURING_TEXT',''),
 'after': os.environ.get('AFTER_TEXT',''),
 'auth_answer': os.environ.get('AUTH_ANSWER',''),
 'before_seconds': os.environ.get('BEFORE_SECONDS'),
 'script_reopen_detected': os.environ.get('REOPEN_DETECTED')=='0',
 'restore_ok': os.environ.get('RESTORE_OK'),
 'disablesleep_after_test': os.environ.get('NOW_DISABLED'),
 'monitor_exit_code': os.environ.get('MONITOR_RC'),
}
open(sys.argv[1],'w').write(json.dumps(meta,indent=2,sort_keys=True)+'\n')
PY
python3 "$ROOT/scripts/analyze-long-delay-self-lock-auth.py" "$LOG" "$META" "$ANALYSIS" > "$EVIDENCE/long-delay-self-lock-auth-analysis-print.json" 2>&1
analysis_rc=$?
python3 - "$ANALYSIS" <<'PY' | tee "$SUMMARY"
import json,sys
try: d=json.load(open(sys.argv[1]))
except Exception: d={'pass':False,'checks':{}}
print('pass:',d.get('pass'))
for k,v in sorted((d.get('checks') or {}).items()): print(f'{k}: {v}')
print('seconds_close_to_reopen:',d.get('seconds_close_to_reopen'))
print('seconds_close_to_interactive_restore_upper_bound:',d.get('seconds_close_to_interactive_restore_upper_bound'))
print('direct_lid_reopen_seen:',d.get('direct_lid_reopen_seen'))
print('reopen_evidence_type:',d.get('reopen_evidence_type'))
print('auth_answer:',d.get('auth_answer'))
print('before:',d.get('before'))
print('during:',d.get('during'))
print('after:',d.get('after'))
print('monitor_exit_code:',d.get('monitor_exit_code'))
print('disablesleep_after_test:',d.get('disablesleep_after_test'))
PY
if [[ "$analysis_rc" == 0 ]]; then
  python3 - "$ANALYSIS" <<'PY'
import json,sys
raise SystemExit(0 if json.load(open(sys.argv[1])).get('pass') is True else 1)
PY
  exit $?
fi
exit 1
