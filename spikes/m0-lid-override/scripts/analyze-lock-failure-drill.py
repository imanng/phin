#!/usr/bin/env python3
import json, sys
from pathlib import Path

if len(sys.argv) not in {4, 5}:
    print('usage: analyze-lock-failure-drill.py LOG.jsonl HELPER_STATUS.json OUT.json [PMSET_LOG.txt]', file=sys.stderr)
    raise SystemExit(2)

log_path, status_path, out_path = map(Path, sys.argv[1:4])
pmset_path = Path(sys.argv[4]) if len(sys.argv) == 5 else None
events = []
for line in log_path.read_text(encoding='utf-8', errors='replace').splitlines() if log_path.exists() else []:
    try:
        events.append(json.loads(line))
    except json.JSONDecodeError:
        pass
try:
    status = json.loads(status_path.read_text(encoding='utf-8', errors='replace'))
except Exception:
    status = {}

def wall(event, default=None):
    return event.get('wall_seconds', default)

def clock_offset(event):
    if 'mach_continuous_seconds' not in event or 'mach_absolute_seconds' not in event:
        return None
    return event['mach_continuous_seconds'] - event['mach_absolute_seconds']

acquire_events = [e for e in events if e.get('event') == 'override_acquire_result']
lock_attempts = [e for e in events if e.get('event') == 'self_lock_attempt']
confirmations = [e for e in events if e.get('event') == 'self_lock_confirmation']
lid_close = next((e for e in events if e.get('event') == 'lid_state_changed' and e.get('current') is True), None)
confirmation = confirmations[0] if confirmations else {}
confirmation_wall = wall(confirmation)
release = None
if confirmation_wall is not None:
    for event in events:
        if event.get('event') == 'override_release_result' and wall(event, 0) >= confirmation_wall and event.get('reason') == 'self-lock confirmation failed':
            release = event
            break
release = release or next((e for e in events if e.get('event') == 'override_release_result' and e.get('reason') == 'self-lock confirmation failed'), None)
release_result = (release or {}).get('result') or {}
release_wall = wall(release) if release else None
post_release = [e for e in events if release_wall is not None and wall(e, 0) >= release_wall]
post_power = [e for e in post_release if e.get('event') in {'power_notification', 'workspace_power_notification'}]
sleep_names = {'system_will_sleep', 'can_system_sleep', 'will_sleep'}
wake_names = {'system_will_power_on', 'system_has_powered_on', 'did_wake'}
sleep_event = next((e for e in post_power if e.get('name') in sleep_names), None)
wake_event = next((e for e in post_power if e.get('name') in wake_names), None)
post_gaps = [wall(b) - wall(a) for a, b in zip(post_release, post_release[1:]) if wall(a) is not None and wall(b) is not None]
post_offsets = [clock_offset(e) for e in post_release if clock_offset(e) is not None]
clock_delta = (post_offsets[-1] - post_offsets[0]) if len(post_offsets) > 1 else None
max_gap = max(post_gaps) if post_gaps else None
lid_close_to_release = (release_wall - wall(lid_close)) if release_wall is not None and lid_close and wall(lid_close) is not None else None
release_to_sleep = (wall(sleep_event) - release_wall) if sleep_event and release_wall is not None else None
pmset_entering_sleep_lines = []
if pmset_path is not None and release_wall is not None and pmset_path.exists():
    import re
    from datetime import datetime
    for line in pmset_path.read_text(encoding='utf-8', errors='replace').splitlines():
        if 'Entering Sleep' not in line:
            continue
        match = re.match(r'(\d{4}-\d\d-\d\d \d\d:\d\d:\d\d) ([+-]\d{4})\s+', line)
        if not match:
            continue
        try:
            epoch = datetime.strptime(match.group(1) + ' ' + match.group(2), '%Y-%m-%d %H:%M:%S %z').timestamp()
        except ValueError:
            continue
        if epoch >= release_wall - 1:
            pmset_entering_sleep_lines.append(line.rstrip())
final_power = status.get('power') or {}
journal_present = (status.get('journal') or {}).get('present')
checks = {
    'acquire_ok': bool(acquire_events and (acquire_events[-1].get('result') or {}).get('ok')),
    'lock_attempt_seen': bool(lock_attempts),
    'simulated_confirmation_failure': confirmation.get('simulated_confirmation_failure') is True,
    'confirmation_failed': confirmation.get('confirmed') is False,
    'screen_locked_at_confirmation': confirmation.get('screen_locked') is True,
    'release_after_failed_confirmation': release is not None,
    'release_ok': release_result.get('ok') is True,
    'release_readback_disablesleep_zero': (release_result.get('readback') or {}).get('disablesleep') == 0,
    'sleep_notification_after_release': sleep_event is not None,
    'real_sleep_clock_evidence': bool(max_gap is not None and clock_delta is not None and max_gap >= 3 and clock_delta >= 3),
    'final_disablesleep_zero': final_power.get('disablesleep') == 0,
    'journal_absent': journal_present is False,
}
passed = all(checks.values())
out = {
    'pass': passed,
    'checks': checks,
    'lock_confirmation': confirmation,
    'release_reason': (release or {}).get('reason'),
    'release_result_detail': release_result.get('detail'),
    'seconds_lid_close_to_release': lid_close_to_release,
    'seconds_release_to_sleep_notification': release_to_sleep,
    'sleep_notification_after_release': sleep_event,
    'wake_notification_after_release': wake_event,
    'power_notifications_after_release': [e.get('name') for e in post_power],
    'pmset_entering_sleep_lines_after_release': pmset_entering_sleep_lines,
    'max_wall_gap_after_release_seconds': max_gap,
    'clock_offset_delta_after_release_seconds': clock_delta,
    'final_power': final_power,
    'journal_present': journal_present,
    'monitor_exit_event': next((e for e in reversed(events) if e.get('event') == 'monitor_end'), None),
}
out_path.write_text(json.dumps(out, indent=2, sort_keys=True) + '\n', encoding='utf-8')
print(json.dumps(out, indent=2, sort_keys=True))
sys.exit(0 if passed else 1)
