# M0 report: lid-closed operation proof

| | |
|---|---|
| Generated | 2026-12-14 08:23:33Z |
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
| Apply/readback/release/restore | pass `True`; pmset `0` → `1` → `0` | `apply-release-check.json`, `slice01-analysis.txt` |
| Atomic root-owned journal | interrupted temp write ignored `yes`; corrupt final file rejected `yes`; atomic replace `yes`; file owner `0`, mode `600`; directory owner `0`, mode `700` | `test-journal.json`, slice01 analysis |
| Different signature refused | `rejected_as_expected: Couldn’t communicate with a helper application.` | `bad-client.txt` |
| SMAppService Apple Development behavior | accepted after user approval: re-registration returned ok with status enabled for the Apple Development-signed app/helper; first interactive registration unexpectedly returned Operation not permitted even though approval later enabled the daemon | registration evidence |

## Slice 02 · closed-lid run, lock, release, and real-sleep detection

| Check | Result | Evidence |
|---|---|---|
| 30-minute timestamped closed-lid battery workload | continuous lid-closed before release `1843.963 s`; heartbeats `1812`; max pre-release heartbeat gap `1.062 s`; open before release `no` | `closed-lid-battery-controlled-analysis.json` |
| Battery power throughout | sources `['Battery Power']`; battery percent start/end `[40, 37]` | same |
| Built-in display turns off | display-count-zero while closed `yes`; human answer `yes` | monitor analysis, `pmset-log-controlled-run-tail.txt` |
| Rootless lid detection | close `yes` at `2026-12-12T15:32:56.606Z` in the user-space monitor; initial state and change notifications did not require root | monitor analysis |
| Self-lock confirmed | `yes` | monitor analysis |
| Failed lock confirmation releases override and sleeps | pass `True`; real lock engaged `yes`; override released `0.438 s` after lid close; sleep notification `78.787 s` after release; clock delta `9.414 s`; pmset idle-sleep evidence `yes`; final disablesleep `0`; journal present `no` | `lock-confirmation-failure-analysis.json`, `pmset-log-lock-failure-tail.txt` |
| Reopen requires password | `yes`; one-hour-delay self-lock authentication: pass `True`; self-lock confirmed `yes`; authentication required `yes`; reopen evidence `interactive_restore_upper_bound` with upper bound `275.159 s`; direct lid-open event `no`; original delay restored `yes`; no-self-lock fallback: pass `yes`; sysadminctl delay `300 s` → `3600 s` → `300 s`; no-self-lock monitor refused to acquire; disablesleep after test `0`; original delay restored `yes` | human evidence, `long-delay-self-lock-auth-analysis.json`, `long-password-delay-summary.txt` |
| Release with lid closed followed by sleep | release seen `yes`; sleep notification after release `yes`; macOS slept by itself through idle sleep `yes` with no app sleep request; max post-release wall gap `909.511 s`; clock delta `908.385 s` | controlled run post-release observation, `pmset-log-controlled-post-release.txt` |
| Plain lid-close real sleep | sleep notification `yes`; wake notification `no`; max event gap `592.538 s`; clock delta `592.002 s` | `plain-lid-close-sleep-analysis.txt` |
| Apple menu real sleep | sleep notification `yes`; wake notification `yes`; notifications `['will_sleep', 'system_will_sleep', 'system_will_power_on', 'system_has_powered_on', 'did_wake']`; clock delta `52.027 s` | `apple-menu-sleep-final-analysis.txt` |
| Self-lock-disabled fallback blocks use | `exit_code: 1; screen_lock_status: 2026-12-12 18:12:28.923 sysadminctl[21462:4302803] screenLock delay is 300 seconds; events:; monitor_start ; self_lock_fallback_check 2026-12-12 18:12:28.850 sysadminctl[21458:4302794] screenLock delay is 300 seconds; monitor_abort self-lock disabled and sysadminctl does not require an immediate password; disablesleep_now: 0; pass: yes` | `no-self-lock-fallback-test.jsonl` |

## Slice 03 · failure and recovery drills

| Drill | Result | Evidence |
|---|---|---|
| Normal stop restores exact values | slice01 pass `True` | `apply-release-check.json` |
| `kill -9` | `kind: kill-9; monitor_pid: 17988; disablesleep_before: 1; disablesleep_after: 0; seconds_until_restored_after_trigger: 0.8; log: kill-drill.jsonl` | `kill-drill.jsonl` |
| SIGSTOP/stopped renewals | `kind: sigstop-renewal-expiry; monitor_pid: 19723; grant_lifetime_seconds: 8; sigstop_sent_after_fresh_successful_renewal: yes; seconds_until_restored_after_sigstop: 8.354; disablesleep_after: 0; log: hang-drill.jsonl` | `hang-drill.jsonl` |
| Helper restart with pending journal | `kind: helper-restart-pending-journal; monitor_pid: 19389; old_helper_pid: 92709; new_helper_pid: 19626; administrator_command_exit_code: 0; disablesleep_before_restart: 1; disablesleep_after_restart: 0; seconds_until_restored_after_admin_prompt_started: 5.659; note: elapsed includes user approval time; this drill's acceptance is successful pending restoration, not a fixed latency target; log: helper-restart-drill.jsonl` | `helper-restart-drill.jsonl` |
| Reboot with pending journal | pass `True`; restored before helper listener `yes`; service-start-to-restore `1.066 s`; kernel-boot-to-restore `51.027 s`; disablesleep `0`; journal present `no` | `post-reboot-analysis.txt`, `post-reboot-helper-log.txt` |
| Lock/logout/fast-user-switching ownership | screen lock evidence is positive when controlled-run renewals continue while locked; fast user switching pass `yes`; failed renewals `41`; first failure `caller uid 501 does not own active desktop session uid 0`; journal present `False`; disablesleep `0`; helper restoration log lines `0`; logout pass `yes`; failed renewals `108`; first failure `caller uid 501 does not own active desktop session uid 0`; journal present `False`; disablesleep `0`; helper restoration log lines `1` | `desktop-switch-summary.txt`, `desktop-logout-summary.txt`, `notes.md` |

## Slice 04 · readings, comparison, and decision

| Check | Result | Evidence |
|---|---|---|
| Battery temperature source | `AppleSmartBatteryPack.BatteryData.Temperature`; source and hundredths-of-°C unit interpretation established; `Temperature` and `VirtualTemperature` agree as a second IORegistry reading, but they may share the same gas-gauge sensor; `powermetrics` exposes no battery temperature, so fully independent sensor verification is unavailable and recorded as a limitation | `battery-temperature-source-detail.txt`, `battery-temperature-crosscheck-conclusion.txt` |
| Temperature range in main run | `31.190 °C` to `33.590 °C` | monitor analysis |
| Battery versus AC comparison | battery continuous closed `1843.963 s`, max pre-release heartbeat gap `1.062 s`; AC continuous closed `129.837 s`, max heartbeat gap `1.352 s`; self-lock `yes`; display-off `yes`; release `yes` | `closed-lid-ac-analysis.json`, controlled battery analysis |
| Must self-test run on battery? | no evidence that it must: closed-lid continuity, self-lock, display-off, and clean release worked on both battery and AC. The AC comparison was short, so it does not measure endurance or thermals, but M0 found no power-source behavioral difference. Decision for production planning: the self-test can run on the current power source and does not need to require battery. | this report |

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
# M0 hardware run notes
- Started 2026-12-12T07:52:41Z; recovery command recorded.
- Slice 01 passed: acquire_ok: True;release_ok: True;pmset_disablesleep_before: 0;pmset_disablesleep_during: 1;pmset_disablesleep_after: 0;helper_readback_during_disablesleep: 1;journal_owner_account_id: 0;journal_permissions_octal: 600;journal_directory_owner_account_id: 0;journal_directory_permissions_octal: 700;pass: True;
- Battery run answers: password=yes slept=no display=yes
- Slice 02 assessment: strong positive evidence, but strict duration was 29.67 minutes closed and power assertions confound post-release sleep interpretation. See slice02-assessment.txt.
- Kill drill passed: settings restored 0.8 seconds after kill -9; journal absent afterward.
- Initial SIGSTOP drill exposed a design violation: restoration took 10.287 seconds because grant lifetime was 10 seconds plus the 1-second enforcement loop. Grant lifetime was reduced to 8 seconds.
- Retuned SIGSTOP drill passed: frozen immediately after a successful renewal; settings restored 8.354 seconds after SIGSTOP; journal absent afterward.
- Helper-restart drill passed: launchctl kickstart replaced helper pid 92709 with 19626 while a journal was pending; new helper restored disablesleep to 0 and cleared the journal. Elapsed 5.659 seconds included user approval time.
- No-self-lock fallback test passed in blocking direction: with sysadminctl delay 300 seconds, run-closed-lid-test --no-self-lock refused to acquire the override and left disablesleep at 0.
- Plain lid-close real-sleep baseline passed after suppressing Orca caffeinate and shutting down the iOS Simulator: lid close was detected rootlessly, system_will_sleep fired immediately, wall gap was 592.538 seconds, and continuous-minus-absolute clock offset advanced 592.002 seconds. Instrumentation at that time did not capture the wake notification.
- Apple-menu real-sleep detection passed with corrected instrumentation: workspace will_sleep, IO system_will_sleep, IO system_will_power_on, IO system_has_powered_on, and workspace did_wake were all captured. Wall gap was about 53 seconds and continuous-minus-absolute clock offset advanced about 52 seconds.
- A later plain-lid instrumentation rerun recorded no lid-close and is preserved only as a no-close control. Canonical plain-lid evidence remains the clean successful baseline plus the complete Apple-menu wake-notification chain.
- Controlled 30.73-minute run passed strict duration and continuity. User confirmed reopening required password/Touch ID. Release was followed by real idle sleep while lid remained closed.
- Long-password-delay fallback passed: delay was temporarily set to 3600 seconds; the no-self-lock monitor refused to acquire the override, disablesleep stayed 0, and the original 300-second delay was restored.
- Battery temperature cross-check: sudo powermetrics battery sampler exposed percent only, not temperature. IORegistry Temperature and VirtualTemperature agree on raw value/units, but no fully independent built-in sensor reading was found.
- Two-minute AC comparison passed: 129.84 seconds continuously closed, self-lock confirmed, display count zero, no sleep notifications, release clean, and maximum heartbeat gap 1.352 seconds versus 1.062 seconds in the controlled battery run. No meaningful battery/AC continuity difference was observed.
- Fast-user-switching ownership drill passed: while phinm0test (uid 502) owned the active console, renewals from niko (uid 501) were rejected with "caller uid 501 does not own active desktop session uid 502"; the grant expired automatically, disablesleep restored to 0, and the journal was absent. Screen-lock ownership remains positive because renewals continued throughout the locked controlled run.
- An earlier logout drill was armed but postponed by the user before logout; it was deliberately disarmed and is not evidence. The completed 2026-12-14 drill below supersedes it.
- Logout ownership drill passed: when niko logged out, renewals were rejected with "caller uid 501 does not own active desktop session uid 0"; the final grant expired at 2026-12-14T06:25:26.862Z, PhinM0Helper logged restoration complete at 2026-12-14 13:25:27.757 local time, later renewals reported "no active override grant", disablesleep was 0, and the journal was absent.
- Reboot drill passed: RunAtLoad launched the helper automatically after reboot; restoration completed 1.066 seconds after helper service start and before the helper opened its XPC listener. disablesleep and both lowpowermode values were 0 and the journal was absent. Kernel-boot-to-restore was 51.027 seconds because normal macOS kernel/boot sequencing preceded user-space launch; the acceptance property is restoration before app/helper IPC, which was satisfied.
- Lock-confirmation failure drill passed: a test-only injection kept the real private lock call but forced a negative confirmation; the screen really locked, the helper released the override 0.438 seconds after lid close, macOS entered idle sleep 83.1 seconds after release (sleep notification after 78.8 seconds), the continuous/absolute clock offset advanced 9.414 seconds during a short sleep/dark-wake interval, final disablesleep was 0, and the journal was absent.
- One-hour-delay self-lock authentication drill passed after correcting the analyzer: sysadminctl delay was 3600 seconds, lid close triggered confirmed private self-lock, the user reported authentication was required on return, and the interactive restore timestamp gives a 275.159-second upper bound well inside the one-hour delay. The monitor had exited before reopening, so there is no direct lid-open event; original 300-second delay was restored and disablesleep ended at 0.
- Human go/no-go decision: GO recorded explicitly by niko at 2026-12-14T08:23:33Z; documented caveats remain production-hardening items, especially production lock pass/fail retesting in M4.
```

## Human go/no-go decision

**Decision:** **GO** — recorded by `niko` at `2026-12-14T08:23:33Z`.

**Decision evidence summary:** Core hardware behavior passed on Mac14,9/macOS 27.2.1: continuous closed-lid battery operation `1843.963 s` with max pre-release heartbeat gap `1.062 s`, self-lock and authentication including the one-hour-delay drill, idle sleep after release, real-sleep detection, restoration after normal stop/kill/hang/helper restart/reboot/logout/fast user switching, and no meaningful battery/AC continuity difference. Documented caveats: battery temperature is internally cross-checked but has no fully independent built-in sensor reading; the lock-confirmation failure path was fault-injected rather than naturally occurring; the AC comparison was short; the one-hour authentication drill lacks a direct lid-open event but has human confirmation and a 275.159-second upper bound. Production M4 must retest lock pass/fail paths in the production implementation.

**Maintainer note:** Explicit maintainer go after evidence review; documented caveats remain production-hardening items, especially production lock pass/fail retesting in M4.

If no-go, stop this plan and reopen the design.
