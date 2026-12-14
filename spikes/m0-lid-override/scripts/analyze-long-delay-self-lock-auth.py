#!/usr/bin/env python3
import json, re, sys
from datetime import datetime
from pathlib import Path

if len(sys.argv) != 4:
    print('usage: analyze-long-delay-self-lock-auth.py LOG.jsonl METADATA.json OUT.json', file=sys.stderr)
    raise SystemExit(2)
log_path, metadata_path, out_path = map(Path, sys.argv[1:])
events=[]
if log_path.exists():
    for line in log_path.read_text(encoding='utf-8', errors='replace').splitlines():
        try: events.append(json.loads(line))
        except json.JSONDecodeError: pass
try:
    metadata=json.loads(metadata_path.read_text(encoding='utf-8', errors='replace'))
except Exception:
    metadata={}

def delay_seconds(text):
    match=re.search(r'screenLock delay is (\d+) seconds', text or '')
    return int(match.group(1)) if match else None

def sysadminctl_epoch(text):
    match=re.search(r'(\d{4}-\d\d-\d\d \d\d:\d\d:\d\d)(?:\.\d+)?', text or '')
    if not match: return None
    try:
        return datetime.strptime(match.group(1), '%Y-%m-%d %H:%M:%S').timestamp()
    except ValueError:
        return None

close=None; open_after=None
for e in events:
    if e.get('event')=='lid_state_changed' and e.get('current') is True and close is None:
        close=e
    elif close is not None and open_after is None and e.get('event')=='lid_state_changed' and e.get('current') is False:
        open_after=e
lock=next((e for e in events if e.get('event')=='self_lock_confirmation'),{})
acquire=next((e for e in events if e.get('event')=='override_acquire_result'),{})
releases=[e for e in events if e.get('event')=='override_release_result']
release=releases[-1] if releases else {}
close_to_open=(open_after.get('wall_seconds')-close.get('wall_seconds')) if close and open_after else None
before=metadata.get('before','')
during=metadata.get('during','')
after=metadata.get('after','')
auth_answer=metadata.get('auth_answer','')
before_delay=delay_seconds(before)
after_delay=delay_seconds(after)
close_wall=close.get('wall_seconds') if close else None
after_epoch=sysadminctl_epoch(after)
close_to_interactive_restore=(after_epoch-close_wall) if after_epoch is not None and close_wall is not None else None
reopen_evidence_type='none'
if close_to_open is not None and 0 < close_to_open < 3600:
    reopen_evidence_type='direct_lid_event'
elif auth_answer.strip().lower()=='yes' and close_to_interactive_restore is not None and 0 < close_to_interactive_restore < 3600:
    reopen_evidence_type='interactive_restore_upper_bound'
checks={
    'delay_set_to_3600': delay_seconds(during)==3600,
    'acquire_ok': (acquire.get('result') or {}).get('ok') is True,
    'lid_close_seen': close is not None,
    'self_lock_confirmed': lock.get('confirmed') is True or lock.get('screen_locked') is True,
    'human_authentication_required': auth_answer.strip().lower()=='yes',
    'reopening_within_one_hour_delay': reopen_evidence_type != 'none',
    'release_ok': (release.get('result') or {}).get('ok') is True,
    'disablesleep_zero_after_test': str(metadata.get('disablesleep_after_test'))=='0',
    'original_delay_restored': metadata.get('restore_ok')=='yes' and after_delay is not None and after_delay==before_delay,
}
out={
    'pass': all(checks.values()),
    'checks': checks,
    'before': before,
    'during': during,
    'after': after,
    'auth_answer': auth_answer,
    'seconds_close_to_reopen': close_to_open,
    'seconds_close_to_interactive_restore_upper_bound': close_to_interactive_restore,
    'direct_lid_reopen_seen': open_after is not None,
    'reopen_evidence_type': reopen_evidence_type,
    'reopen_evidence_note': 'direct lid event missing means the monitor ended before reopening; the interactive restore timestamp is an upper bound because the user had to return to the desktop to answer and restore the setting',
    'self_lock_confirmation': lock,
    'release_reason': release.get('reason'),
    'monitor_exit_code': metadata.get('monitor_exit_code'),
    'disablesleep_after_test': metadata.get('disablesleep_after_test'),
    'script_reopen_detected': metadata.get('script_reopen_detected'),
}
out_path.write_text(json.dumps(out,indent=2,sort_keys=True)+'\n', encoding='utf-8')
print(json.dumps(out,indent=2,sort_keys=True))
sys.exit(0 if out['pass'] else 1)
