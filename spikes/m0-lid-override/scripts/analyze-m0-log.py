#!/usr/bin/env python3
import json, sys
from pathlib import Path

if len(sys.argv) != 4:
    print("usage: analyze-m0-log.py LOG.jsonl OUT.json OUT.txt", file=sys.stderr)
    raise SystemExit(2)
log_path, json_out, text_out = map(Path, sys.argv[1:])
events = []
for line in log_path.read_text(encoding='utf-8').splitlines():
    try:
        events.append(json.loads(line))
    except json.JSONDecodeError:
        pass
heartbeats = [e for e in events if e.get('event') == 'heartbeat']
gaps = [b.get('wall_seconds', 0) - a.get('wall_seconds', 0) for a, b in zip(heartbeats, heartbeats[1:])]
event_gaps = [b.get('wall_seconds', 0) - a.get('wall_seconds', 0) for a, b in zip(events, events[1:])]
lid_changes = [e for e in events if e.get('event') == 'lid_state_changed']
power_events = [e for e in events if e.get('event') in {'power_notification', 'workspace_power_notification'}]
lock_events = [e for e in events if e.get('event') == 'self_lock_confirmation']
acquire_events = [e for e in events if e.get('event') == 'override_acquire_result']
release_events = [e for e in events if e.get('event') == 'override_release_result']

def facts_of(event):
    return event.get('facts') or event.get('initial_facts') or {}

def clock_offset(event):
    if 'mach_continuous_seconds' not in event or 'mach_absolute_seconds' not in event:
        return None
    return event.get('mach_continuous_seconds') - event.get('mach_absolute_seconds')
seen_close = False
open_after_close = False
for e in lid_changes:
    if e.get('current') is True:
        seen_close = True
    if seen_close and e.get('current') is False:
        open_after_close = True
first = heartbeats[0] if heartbeats else {}
last = heartbeats[-1] if heartbeats else {}
first_event = events[0] if events else {}
last_event = events[-1] if events else {}
first_close_event = next((e for e in lid_changes if e.get('current') is True), None)
release_event = release_events[-1] if release_events else None
release_wall = release_event.get('wall_seconds') if release_event else None
close_wall = first_close_event.get('wall_seconds') if first_close_event else None
open_before_release = False
if close_wall is not None:
    for e in lid_changes:
        if e.get('current') is False and e.get('wall_seconds', 0) > close_wall and (release_wall is None or e.get('wall_seconds', 0) < release_wall):
            open_before_release = True
            break
continuous_closed_before_release = None
if close_wall is not None and release_wall is not None and not open_before_release:
    continuous_closed_before_release = release_wall - close_wall
closed_heartbeats = [e for e in heartbeats if facts_of(e).get('lid_closed') is True]
temperatures = [facts_of(e).get('battery_temperature', {}).get('celsius') for e in heartbeats]
temperatures = [t for t in temperatures if isinstance(t, (int, float))]
power_sources = sorted({facts_of(e).get('power', {}).get('providing_source') for e in heartbeats if facts_of(e).get('power', {}).get('providing_source')})
battery_percents = [facts_of(e).get('power', {}).get('battery_percent') for e in heartbeats]
battery_percents = [x for x in battery_percents if isinstance(x, int)]
analysis = {
    'heartbeat_count': len(heartbeats),
    'first_heartbeat_wall_time': first.get('wall_time'),
    'last_heartbeat_wall_time': last.get('wall_time'),
    'max_wall_gap_seconds': max(gaps) if gaps else None,
    'wall_gaps_over_3_seconds': [round(g, 3) for g in gaps if g > 3],
    'lid_close_seen': seen_close or any((e.get('facts') or {}).get('lid_closed') is True for e in heartbeats),
    'lid_open_after_close_seen': open_after_close,
    'self_lock_confirmed': any(e.get('confirmed') is True or e.get('screen_locked') is True for e in lock_events),
    'sleep_notification_seen': any(e.get('name') in {'system_will_sleep', 'can_system_sleep', 'will_sleep'} for e in power_events),
    'power_notifications': [e.get('name') for e in power_events],
    'acquire_ok': bool(acquire_events and (acquire_events[-1].get('result') or {}).get('ok')),
    'release_ok': bool(release_events and (release_events[-1].get('result') or {}).get('ok')),
    'first_lid_close_wall_time': first_close_event.get('wall_time') if first_close_event else None,
    'lid_open_before_release_seen': open_before_release,
    'continuous_lid_closed_seconds_before_release': continuous_closed_before_release,
    'closed_heartbeat_count': len(closed_heartbeats),
    'display_count_zero_while_closed': any((facts_of(e).get('displays') or {}).get('total') == 0 for e in closed_heartbeats),
    'battery_power_sources_seen': power_sources,
    'battery_percent_start_end': [battery_percents[0], battery_percents[-1]] if battery_percents else None,
    'battery_temperature_min_celsius': min(temperatures) if temperatures else None,
    'battery_temperature_max_celsius': max(temperatures) if temperatures else None,
    'continuous_minus_absolute_start_seconds': (first.get('mach_continuous_seconds') - first.get('mach_absolute_seconds')) if first else None,
    'continuous_minus_absolute_end_seconds': (last.get('mach_continuous_seconds') - last.get('mach_absolute_seconds')) if last else None,
    'continuous_minus_absolute_delta_seconds': ((last.get('mach_continuous_seconds') - last.get('mach_absolute_seconds')) - (first.get('mach_continuous_seconds') - first.get('mach_absolute_seconds'))) if first and last else None,
    'max_any_event_wall_gap_seconds': max(event_gaps) if event_gaps else None,
    'any_event_wall_gaps_over_3_seconds': [round(g, 3) for g in event_gaps if g > 3],
    'continuous_minus_absolute_first_event_seconds': (first_event.get('mach_continuous_seconds') - first_event.get('mach_absolute_seconds')) if first_event else None,
    'continuous_minus_absolute_last_event_seconds': (last_event.get('mach_continuous_seconds') - last_event.get('mach_absolute_seconds')) if last_event else None,
    'continuous_minus_absolute_event_delta_seconds': ((last_event.get('mach_continuous_seconds') - last_event.get('mach_absolute_seconds')) - (first_event.get('mach_continuous_seconds') - first_event.get('mach_absolute_seconds'))) if first_event and last_event else None,
    'wake_notification_seen': any(e.get('name') in {'system_has_powered_on', 'system_will_power_on', 'did_wake'} for e in power_events),
}
json_out.write_text(json.dumps(analysis, indent=2, sort_keys=True) + '\n', encoding='utf-8')
text_out.write_text(''.join(f'{k}: {v}\n' for k, v in analysis.items()), encoding='utf-8')
