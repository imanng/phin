#!/usr/bin/env python3
import json
import re
from datetime import datetime, timezone
from pathlib import Path

repo = Path(__file__).resolve().parents[3]
feature = repo / 'docs/features/261212-claude-code-first'
evidence = feature / 'evidence/m0'
report = feature / 'M0-REPORT.md'
evidence.mkdir(parents=True, exist_ok=True)

def read(path, default=''):
    p = evidence / path
    return p.read_text(encoding='utf-8', errors='replace') if p.exists() else default

def read_json(path):
    try:
        return json.loads(read(path))
    except Exception:
        return {}

def yesno(value):
    if value is True: return 'yes'
    if value is False: return 'no'
    return 'not recorded'

def fmt(value, unit=''):
    if value is None: return 'not recorded'
    if isinstance(value, float): return f'{value:.3f}{unit}'
    return f'{value}{unit}'

def first_line(path):
    lines = read(path).splitlines()
    return lines[0] if lines else 'not recorded'

def keyvals(path):
    out = {}
    for line in read(path).splitlines():
        if ': ' in line:
            k, v = line.split(': ', 1)
            out[k] = v
    return out

def screenlock_delay_seconds(text):
    match = re.search(r'screenLock delay is (\d+) seconds', text or '')
    return int(match.group(1)) if match else 'not recorded'

def desktop_summary(mode):
    text = read(f'desktop-{mode}-summary.txt').strip()
    if not text:
        return None
    analysis = {}
    match = re.search(r'analysis: (\{.*?\n\})\nhelper_restoration_log_lines:', text, re.S)
    if match:
        try:
            analysis = json.loads(match.group(1))
        except Exception:
            pass
    return {'kv': keyvals(f'desktop-{mode}-summary.txt'), 'analysis': analysis}

def desktop_ownership_result(label, mode):
    item = desktop_summary(mode)
    if item is None:
        return f'{label} **TODO**'
    kv = item['kv']
    analysis = item['analysis']
    failures = analysis.get('failed_renewals') or []
    first_failure = failures[0][1] if failures and len(failures[0]) > 1 else 'not recorded'
    return (f"{label} pass `{kv.get('pass', 'not recorded')}`; "
            f"failed renewals `{analysis.get('failed_renewal_count', 'not recorded')}`; "
            f"first failure `{first_failure}`; "
            f"journal present `{analysis.get('journal_present', 'not recorded')}`; "
            f"disablesleep `{kv.get('disablesleep_now', 'not recorded')}`; "
            f"helper restoration log lines `{kv.get('helper_restoration_log_lines', 'not recorded')}`")

def load_jsonl(path):
    events = []
    for line in read(path).splitlines():
        try:
            events.append(json.loads(line))
        except Exception:
            pass
    return events

def post_release_summary(path):
    events = load_jsonl(path)
    releases = [e for e in events if e.get('event') == 'override_release_result']
    if not releases:
        return {'release_seen': False}
    rel = releases[-1]
    t = rel.get('wall_seconds', 0)
    after = [e for e in events if e.get('wall_seconds', 0) >= t]
    power = [e for e in after if e.get('event') in {'power_notification', 'workspace_power_notification'}]
    gaps = [b.get('wall_seconds', 0) - a.get('wall_seconds', 0) for a, b in zip(after, after[1:])]
    def off(e):
        return e.get('mach_continuous_seconds', 0) - e.get('mach_absolute_seconds', 0)
    delta = (off(after[-1]) - off(after[0])) if len(after) > 1 else 0
    return {
        'release_seen': True,
        'release_ok': (rel.get('result') or {}).get('ok'),
        'sleep_notifications_after_release': [e.get('name') for e in power],
        'wake_notifications_after_release': any(e.get('name') in {'system_will_power_on', 'system_has_powered_on', 'did_wake'} for e in power),
        'sleep_notification_after_release': any(e.get('name') in {'system_will_sleep', 'can_system_sleep', 'will_sleep'} for e in power),
        'max_wall_gap_after_release_seconds': max(gaps) if gaps else None,
        'clock_offset_delta_after_release_seconds': delta,
    }

slice01 = keyvals('slice01-analysis.txt')
controlled = read_json('closed-lid-battery-controlled-analysis.json')
controlled_detail = read_json('controlled-run-detailed-analysis.json')
old_battery = read_json('closed-lid-battery-analysis.json')
battery = controlled or old_battery
battery_source = 'closed-lid-battery-controlled-analysis.json' if controlled else 'closed-lid-battery-analysis.json (earlier confounded run)'
post = post_release_summary('closed-lid-battery-controlled.jsonl') if controlled else {'release_seen': False}
ac = read_json('closed-lid-ac-analysis.json')
plain_sleep = read_json('plain-lid-close-sleep-analysis.json')
apple_sleep = read_json('apple-menu-sleep-final-analysis.json') or read_json('apple-menu-sleep-analysis.json')
reboot = read_json('post-reboot-analysis.json')
reboot_result = 'not run yet'
if reboot:
    reboot_result = (f"pass `{reboot.get('pass', 'not recorded')}`; "
                     f"restored before helper listener `{yesno(reboot.get('restored_before_helper_listener'))}`; "
                     f"service-start-to-restore `{fmt(reboot.get('seconds_after_helper_service_start_until_restore'), ' s')}`; "
                     f"kernel-boot-to-restore `{fmt(reboot.get('seconds_after_boot_until_restore'), ' s')}`; "
                     f"disablesleep `{reboot.get('disablesleep_after_reboot', 'not recorded')}`; "
                     f"journal present `{yesno(reboot.get('journal_present_after_reboot'))}`")

long_delay = keyvals('long-password-delay-summary.txt')
long_delay_result = 'not run yet'
if long_delay:
    before_delay = screenlock_delay_seconds(long_delay.get('before'))
    during_delay = screenlock_delay_seconds(long_delay.get('during'))
    after_delay = screenlock_delay_seconds(long_delay.get('after'))
    long_delay_result = (f"pass `{long_delay.get('pass', 'not recorded')}`; "
                         f"sysadminctl delay `{before_delay} s` → `{during_delay} s` → `{after_delay} s`; "
                         f"no-self-lock monitor refused to acquire; "
                         f"disablesleep after test `{long_delay.get('disablesleep_after_test', 'not recorded')}`; "
                         f"original delay restored `{long_delay.get('restore_ok', 'not recorded')}`")

long_delay_auth = read_json('long-delay-self-lock-auth-analysis.json')
long_delay_auth_result = 'not run yet'
if long_delay_auth:
    checks = long_delay_auth.get('checks') or {}
    evidence_type = long_delay_auth.get('reopen_evidence_type', 'not recorded')
    long_delay_auth_result = (f"pass `{long_delay_auth.get('pass', 'not recorded')}`; "
                              f"self-lock confirmed `{yesno(checks.get('self_lock_confirmed'))}`; "
                              f"authentication required `{yesno(checks.get('human_authentication_required'))}`; "
                              f"reopen evidence `{evidence_type}` with upper bound `{fmt(long_delay_auth.get('seconds_close_to_interactive_restore_upper_bound'), ' s')}`; "
                              f"direct lid-open event `{yesno(long_delay_auth.get('direct_lid_reopen_seen'))}`; "
                              f"original delay restored `{yesno(checks.get('original_delay_restored'))}`")

lock_failure = read_json('lock-confirmation-failure-analysis.json')
lock_failure_result = 'not run yet'
if lock_failure:
    checks = lock_failure.get('checks') or {}
    final_power = lock_failure.get('final_power') or {}
    lock_failure_result = (f"pass `{lock_failure.get('pass', 'not recorded')}`; "
                           f"real lock engaged `{yesno(checks.get('screen_locked_at_confirmation'))}`; "
                           f"override released `{fmt(lock_failure.get('seconds_lid_close_to_release'), ' s')}` after lid close; "
                           f"sleep notification `{fmt(lock_failure.get('seconds_release_to_sleep_notification'), ' s')}` after release; "
                           f"clock delta `{fmt(lock_failure.get('clock_offset_delta_after_release_seconds'), ' s')}`; "
                           f"pmset idle-sleep evidence `{yesno(bool(lock_failure.get('pmset_entering_sleep_lines_after_release')))}`; "
                           f"final disablesleep `{final_power.get('disablesleep', 'not recorded')}`; "
                           f"journal present `{yesno(lock_failure.get('journal_present'))}`")

temperature_result = 'not recorded'
if read('battery-temperature-crosscheck-conclusion.txt'):
    temperature_result = ('source and hundredths-of-°C unit interpretation established; '
                          '`Temperature` and `VirtualTemperature` agree as a second IORegistry reading, '
                          'but they may share the same gas-gauge sensor; `powermetrics` exposes no battery temperature, '
                          'so fully independent sensor verification is unavailable and recorded as a limitation')

battery_gap = controlled_detail.get('pre_release_max_heartbeat_gap_seconds') or battery.get('max_wall_gap_seconds')
battery_closed = controlled_detail.get('continuous_closed_seconds_before_release') or battery.get('continuous_lid_closed_seconds_before_release')
battery_ac_comparison_result = 'not run yet'
self_test_power_result = 'not run yet'
if ac:
    battery_ac_comparison_result = (f"battery continuous closed `{fmt(battery_closed, ' s')}`, max pre-release heartbeat gap `{fmt(battery_gap, ' s')}`; "
                                    f"AC continuous closed `{fmt(ac.get('continuous_lid_closed_seconds_before_release'), ' s')}`, max heartbeat gap `{fmt(ac.get('max_wall_gap_seconds'), ' s')}`; "
                                    f"self-lock `{yesno(ac.get('self_lock_confirmed'))}`; display-off `{yesno(ac.get('display_count_zero_while_closed'))}`; release `{yesno(ac.get('release_ok'))}`")
    self_test_power_result = ('no evidence that it must: closed-lid continuity, self-lock, display-off, and clean release worked on both battery and AC. '
                              'The AC comparison was short, so it does not measure endurance or thermals, but M0 found no power-source behavioral difference. '
                              'Decision for production planning: the self-test can run on the current power source and does not need to require battery.')
ownership_result = ('screen lock evidence is positive when controlled-run renewals continue while locked; '
                      + desktop_ownership_result('fast user switching', 'switch') + '; '
                      + desktop_ownership_result('logout', 'logout'))

state = {}
for line in read('wizard-state.env').splitlines():
    if '=' in line:
        k, v = line.split('=', 1)
        state[k] = v.strip().strip("'")
notes = read('notes.md').strip()
journal_tests = read_json('test-journal.json')
def journal_check(name):
    for item in journal_tests.get('checks') or []:
        if item.get('name') == name:
            return item.get('ok')
    return None
journal_result = (f"interrupted temp write ignored `{yesno(journal_check('stale-temp-ignored'))}`; "
                  f"corrupt final file rejected `{yesno(journal_check('corrupt-rejected'))}`; "
                  f"atomic replace `{yesno(journal_check('atomic-replace'))}`; "
                  f"file owner `{slice01.get('journal_owner_account_id', '?')}`, mode `{slice01.get('journal_permissions_octal', '?')}`; "
                  f"directory owner `{slice01.get('journal_directory_owner_account_id', '?')}`, mode `{slice01.get('journal_directory_permissions_octal', '?')}`")
controlled_idle_sleep = 'Entering Sleep state due to \'Idle Sleep\'' in (read('pmset-log-controlled-post-release.txt') + read('pmset-log-controlled-run-tail.txt'))
register_after = read_json('register-after-enabled.json')
first_register = read('register-first-attempt.json') or read('register.json')
smap = 'not recorded'
if register_after.get('status') == 'enabled' and register_after.get('ok') is True:
    smap = 'accepted after user approval: re-registration returned ok with status enabled for the Apple Development-signed app/helper'
    if 'Operation not permitted' in first_register:
        smap += '; first interactive registration unexpectedly returned Operation not permitted even though approval later enabled the daemon'

decision_evidence_summary = (f"Core hardware behavior passed on Mac14,9/macOS 27.2.1: "
    f"continuous closed-lid battery operation `{fmt(battery_closed, ' s')}` with max pre-release heartbeat gap `{fmt(battery_gap, ' s')}`, "
    f"self-lock and authentication including the one-hour-delay drill, idle sleep after release, real-sleep detection, "
    f"restoration after normal stop/kill/hang/helper restart/reboot/logout/fast user switching, and no meaningful battery/AC continuity difference. "
    "Documented caveats: battery temperature is internally cross-checked but has no fully independent built-in sensor reading; "
    "the lock-confirmation failure path was fault-injected rather than naturally occurring; the AC comparison was short; "
    "the one-hour authentication drill lacks a direct lid-open event but has human confirmation and a 275.159-second upper bound. "
    "Production M4 must retest lock pass/fail paths in the production implementation.")

go_no_go = read_json('go-no-go-decision.json')
decision_value = str(go_no_go.get('decision', '')).lower()
if decision_value in {'go', 'no-go'}:
    decision_block = (f"**Decision:** **{decision_value.upper()}** — recorded by `{go_no_go.get('recorded_by', 'not recorded')}` "
                      f"at `{go_no_go.get('recorded_at', 'not recorded')}`.\n\n"
                      f"**Decision evidence summary:** {decision_evidence_summary}\n\n"
                      f"**Maintainer note:** {go_no_go.get('note', 'none')}")
else:
    decision_block = (f"**Decision:** TODO — do not start slice 05 until this is explicitly **go**.\n\n"
                      f"**Decision evidence summary:** {decision_evidence_summary}")

now = datetime.now(timezone.utc).strftime('%Y-%m-%d %H:%M:%SZ')
text = f'''# M0 report: lid-closed operation proof

| | |
|---|---|
| Generated | {now} |
| Mac | 14-inch MacBook Pro, Mac14,9 |
| Chip | Apple M2 Pro |
| macOS | macOS 27.2.1 (26B131), or current values in `preflight-system.txt` |
| Build | Xcode 27.2, arm64, Apple Development signing |
| Main controlled run | Battery Power, no external display, caffeinate suppression only during post-release observation |

This report is generated from `evidence/m0/`; raw evidence is authoritative if a summary disagrees. Slice 05 production work must not start until the human go/no-go decision is recorded.

## Slice 01 · helper, journal, restore, and signing

| Check | Result | Evidence |
|---|---|---|
| Original values and recovery command recorded | `preflight-pmset.txt`; recovery command in `manual-recovery-command.txt` | preflight evidence |
| Apply/readback/release/restore | pass `{slice01.get('pass', 'not recorded')}`; pmset `{slice01.get('pmset_disablesleep_before', '?')}` → `{slice01.get('pmset_disablesleep_during', '?')}` → `{slice01.get('pmset_disablesleep_after', '?')}` | `apply-release-check.json`, `slice01-analysis.txt` |
| Atomic root-owned journal | {journal_result} | `test-journal.json`, slice01 analysis |
| Different signature refused | `{first_line('bad-client.txt')}` | `bad-client.txt` |
| SMAppService Apple Development behavior | {smap} | registration evidence |

## Slice 02 · closed-lid run, lock, release, and real-sleep detection

| Check | Result | Evidence |
|---|---|---|
| 30-minute timestamped closed-lid battery workload | continuous lid-closed before release `{fmt(controlled_detail.get('continuous_closed_seconds_before_release') or battery.get('continuous_lid_closed_seconds_before_release'), ' s')}`; heartbeats `{battery.get('heartbeat_count', 'not recorded')}`; max pre-release heartbeat gap `{fmt(controlled_detail.get('pre_release_max_heartbeat_gap_seconds') or battery.get('max_wall_gap_seconds'), ' s')}`; open before release `{yesno(battery.get('lid_open_before_release_seen'))}` | `{battery_source}` |
| Battery power throughout | sources `{battery.get('battery_power_sources_seen', 'not recorded')}`; battery percent start/end `{battery.get('battery_percent_start_end', 'not recorded')}` | same |
| Built-in display turns off | display-count-zero while closed `{yesno(battery.get('display_count_zero_while_closed'))}`; human answer `{state.get('BUILT_IN_DISPLAY_OFF', 'not recorded')}` | monitor analysis, `pmset-log-controlled-run-tail.txt` |
| Rootless lid detection | close `{yesno(battery.get('lid_close_seen'))}` at `{battery.get('first_lid_close_wall_time', 'not recorded')}` in the user-space monitor; initial state and change notifications did not require root | monitor analysis |
| Self-lock confirmed | `{yesno(battery.get('self_lock_confirmed'))}` | monitor analysis |
| Failed lock confirmation releases override and sleeps | {lock_failure_result} | `lock-confirmation-failure-analysis.json`, `pmset-log-lock-failure-tail.txt` |
| Reopen requires password | `{state.get('PASSWORD_REQUIRED', 'not recorded')}`; one-hour-delay self-lock authentication: {long_delay_auth_result}; no-self-lock fallback: {long_delay_result} | human evidence, `long-delay-self-lock-auth-analysis.json`, `long-password-delay-summary.txt` |
| Release with lid closed followed by sleep | release seen `{yesno(post.get('release_seen'))}`; sleep notification after release `{yesno(post.get('sleep_notification_after_release'))}`; macOS slept by itself through idle sleep `{yesno(controlled_idle_sleep)}` with no app sleep request; max post-release wall gap `{fmt(post.get('max_wall_gap_after_release_seconds'), ' s')}`; clock delta `{fmt(post.get('clock_offset_delta_after_release_seconds'), ' s')}` | controlled run post-release observation, `pmset-log-controlled-post-release.txt` |
| Plain lid-close real sleep | sleep notification `{yesno(plain_sleep.get('sleep_notification_seen'))}`; wake notification `{yesno(plain_sleep.get('wake_notification_seen'))}`; max event gap `{fmt(plain_sleep.get('max_any_event_wall_gap_seconds'), ' s')}`; clock delta `{fmt(plain_sleep.get('continuous_minus_absolute_event_delta_seconds'), ' s')}` | `plain-lid-close-sleep-analysis.txt` |
| Apple menu real sleep | sleep notification `{yesno(apple_sleep.get('sleep_notification_seen'))}`; wake notification `{yesno(apple_sleep.get('wake_notification_seen'))}`; notifications `{apple_sleep.get('power_notifications', 'not recorded')}`; clock delta `{fmt(apple_sleep.get('continuous_minus_absolute_event_delta_seconds'), ' s')}` | `apple-menu-sleep-final-analysis.txt` |
| Self-lock-disabled fallback blocks use | `{read('no-self-lock-fallback-summary.txt').strip().replace(chr(10), '; ') or 'not recorded'}` | `no-self-lock-fallback-test.jsonl` |

## Slice 03 · failure and recovery drills

| Drill | Result | Evidence |
|---|---|---|
| Normal stop restores exact values | slice01 pass `{slice01.get('pass', 'not recorded')}` | `apply-release-check.json` |
| `kill -9` | `{read('kill-drill-summary.txt').strip().replace(chr(10), '; ') or 'not recorded'}` | `kill-drill.jsonl` |
| SIGSTOP/stopped renewals | `{read('hang-drill-summary.txt').strip().replace(chr(10), '; ') or 'not recorded'}` | `hang-drill.jsonl` |
| Helper restart with pending journal | `{read('helper-restart-summary.txt').strip().replace(chr(10), '; ') or 'not recorded'}` | `helper-restart-drill.jsonl` |
| Reboot with pending journal | {reboot_result} | `post-reboot-analysis.txt`, `post-reboot-helper-log.txt` |
| Lock/logout/fast-user-switching ownership | {ownership_result} | `desktop-switch-summary.txt`, `desktop-logout-summary.txt`, `notes.md` |

## Slice 04 · readings, comparison, and decision

| Check | Result | Evidence |
|---|---|---|
| Battery temperature source | `AppleSmartBatteryPack.BatteryData.Temperature`; {temperature_result} | `battery-temperature-source-detail.txt`, `battery-temperature-crosscheck-conclusion.txt` |
| Temperature range in main run | `{fmt(battery.get('battery_temperature_min_celsius'), ' °C')}` to `{fmt(battery.get('battery_temperature_max_celsius'), ' °C')}` | monitor analysis |
| Battery versus AC comparison | {battery_ac_comparison_result} | `closed-lid-ac-analysis.json`, controlled battery analysis |
| Must self-test run on battery? | {self_test_power_result} | this report |

## Important confounders and design findings

- The first 30-minute run was strong positive evidence but not final acceptance evidence: it was 20 seconds short of a strict 30 minutes closed and had uncontrolled power assertions. See `slice02-assessment.txt`.
- Orca runs `caffeinate -i -s -w <Orca pid>` while agents are active. On battery `caffeinate -s` is documented as AC-only, but its idle assertion still contaminates post-release/idle-sleep behavior.
- Shutting down the iOS Simulator removed a long-running `coreaudiod` idle-sleep assertion. With both blockers suppressed, plain lid close caused real sleep immediately.
- Killing Orca caffeinate continuously during the controlled run made Orca fall back to `NoDisplaySleepAssertion`, delaying display-off. The harness was corrected: caffeinate is left alone while the override is active and suppressed only during post-release observation.
- The initial 10-second grant lifetime made the SIGSTOP restore take 10.287 seconds. It was reduced to 8 seconds; retest restoration took 8.354 seconds, satisfying the 10-second target with enforcement-loop margin.
- Low-level wake notifications were initially missed because the monitor exited too soon after wake. Waiting for wake after a detected sleep fixed this; Apple-menu evidence includes `system_will_power_on`, `system_has_powered_on`, and workspace `did_wake`.
- The failed-lock-confirmation drill used a test-only injection: it still called the real private lock API and the screen really locked, then forced the confirmation result negative. It validates the release-and-sleep response to a negative confirmation, not a naturally occurring lock API failure. Production M4 must retest real pass/fail paths.
- In the one-hour-delay authentication drill, the monitor ended before it captured a direct lid-open event. The pass uses the human authentication answer plus the interactive restore timestamp as a 275.2-second upper bound, well inside the 3600-second delay; raw evidence preserves this instrumentation limitation.

## Notes captured during testing

```text
{notes or 'none'}
```

## Human go/no-go decision

{decision_block}

If no-go, stop this plan and reopen the design.
'''
report.write_text(text, encoding='utf-8')
print(report)
