#!/usr/bin/env bash
set -euo pipefail
mode="${1:-}"
[[ "$mode" == switch || "$mode" == logout ]] || { echo 'usage: verify-desktop-ownership-test.sh switch|logout' >&2; exit 2; }
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="$ROOT/build/PhinM0Spike.app/Contents/MacOS/PhinM0Spike"
EVIDENCE="$(cd "$ROOT/../../docs/features/261212-claude-code-first/evidence/m0" && pwd)"
LOG="$EVIDENCE/desktop-$mode-drill.jsonl"
ARM="$EVIDENCE/desktop-$mode-armed.txt"
SUMMARY="$EVIDENCE/desktop-$mode-summary.txt"
HELPERLOG="$EVIDENCE/desktop-$mode-helper-log.txt"
value="$(pmset -g 2>/dev/null | awk '$1 ~ /^(SleepDisabled|disablesleep)$/ {print $2; found=1} END {if (!found) print 0}')"
"$APP" helper-status >"$EVIDENCE/desktop-$mode-helper-status.json" 2>&1 || true
since="$(awk -F': ' '/^armed_local:/ {print $2; exit}' "$ARM" 2>/dev/null || true)"
if [[ -n "$since" ]]; then
  log show --start "$since" --info --style compact --predicate 'process == "PhinM0Helper" OR subsystem == "com.github.imanng.phin.m0spike.helper"' >"$HELPERLOG" 2>&1 || true
fi
analysis="$(python3 - "$LOG" "$EVIDENCE/desktop-$mode-helper-status.json" <<'PY'
import json,sys
logp,statusp=sys.argv[1:3]
failed=[]; acquired=False; release=False
try:
 for line in open(logp):
  try:e=json.loads(line)
  except:continue
  if e.get('event')=='override_acquire_result': acquired=bool(e.get('result',{}).get('ok'))
  if e.get('event')=='override_renew_result' and not e.get('result',{}).get('ok'):
   failed.append((e.get('wall_time'),e.get('result',{}).get('detail')))
  if e.get('event')=='override_release_result': release=True
except FileNotFoundError: pass
journal='unknown'
try:
 s=json.load(open(statusp)); journal=s.get('journal',{}).get('present','unknown')
except Exception: pass
print(json.dumps({'acquired':acquired,'failed_renewals':failed[:8],'failed_renewal_count':len(failed),'release_event_seen':release,'journal_present':journal},indent=2))
PY
)"
failed_count="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["failed_renewal_count"])' "$analysis" 2>/dev/null || echo 0)"
journal_present="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["journal_present"])' "$analysis" 2>/dev/null || echo unknown)"
acquired="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["acquired"])' "$analysis" 2>/dev/null || echo unknown)"
restored_log="$(grep -c 'restoration complete' "$HELPERLOG" 2>/dev/null || true)"
restored_log="${restored_log:-0}"
pass=no
safe_state=no
ownership_evidence=no
if [[ "$value" == 0 && ( "$journal_present" == False || "$journal_present" == false ) ]]; then safe_state=yes; fi
if [[ "$failed_count" -gt 0 || "$restored_log" -gt 0 ]]; then ownership_evidence=yes; fi
if [[ "$acquired" == True && "$safe_state" == yes && "$ownership_evidence" == yes ]]; then pass=yes; fi
{
 echo "verified_at: $(date -u +'%Y-%m-%dT%H:%M:%SZ')"
 echo "mode: $mode"
 echo "disablesleep_now: $value"
 echo "analysis: $analysis"
 echo "helper_restoration_log_lines: $restored_log"
 echo "pass: $pass"
} | tee "$SUMMARY"
[[ "$pass" == yes ]]
