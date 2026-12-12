# Phin public beta, Claude Code first: plan

| | |
|---|---|
| Status | Draft for review · 12 Dec 2026 |
| Spec | [SPEC.md](SPEC.md) |
| Product spec | [Phin design spec v1.1](../261206-idea-and-design/phin-design-spec.md), milestones [M0–M5](../261206-idea-and-design/phin-design-spec.md#16-implementation-plan) |

The work is split into 22 slices. Each slice is a narrow but complete path through every layer it touches, and can be shown working on its own. Each slice lists the slices that block it, and any slice whose blockers are done can start. After slice 08, the lid-closed lane and the Claude Code lane run in parallel. The release pipeline joins them once the helper exists.

## How to use this plan

- **Done** means three things:
  - the acceptance criteria pass;
  - the tests pass in CI;
  - the evidence is recorded in the PR that closes the slice. Evidence is the commands and their output. Hardware checks also record the model, chip, macOS build, power source, and connected displays.
- **Needs a person** marks steps an agent can't do. Schedule them, because they gate the slice.
- New behavior goes into the engine with tests first, and the Swift and CLI layers stay thin ([design spec §19](../261206-idea-and-design/phin-design-spec.md#19-notes-for-coding-agents-working-in-this-repo)).
- If a slice is too big for one sitting, split it along the same vertical lines before starting, and keep the blocking edges true.
- If slice 04 ends in no-go, stop. Everything after it assumes lid-closed mode works.

## Overview

| # | Slice | Milestone | Blocked by |
|---|---|---|---|
| 01 | Lid override spike with journal and restore | M0 | — |
| 02 | Closed-lid run with self-lock | M0 | 01 |
| 03 | Failure and recovery drills | M0 | 01 |
| 04 | Readings, comparison, and go/no-go | M0 | 02, 03 |
| 05 | Production scaffold and CI | M1 | 04 |
| 06 | One-hour session from the menu | M2 | 05 |
| 07 | `phin status` over the socket | M2 | 06 |
| 08 | Durations, caps, grace, and end actions | M3 | 07 |
| 09 | Lid-open safety limits and warnings | M3 | 08 |
| 10 | Real sleep, pause, log, and recovery | M3 | 08 |
| 11 | Approved helper with grants and restoration | M4 | 06 |
| 12 | Lid-closed sessions with self-lock and stricter limits | M4 | 09, 11 |
| 13 | Self-test, tested versions, and update checks | M4 | 12 |
| 14 | Lid-closed failure handling and hardware repeat | M4 | 10, 13 |
| 15 | `phin on`, `off`, and `run` with verified callers | M5 | 08 |
| 16 | Approvals and the AI agents tab | M5 | 15 |
| 17 | Claude Code turn sessions from hooks | M5 | 10, 16 |
| 18 | Waiting for you | M5 | 17 |
| 19 | CLI install and the Claude Code hook installer | M5 | 17 |
| 20 | Signing, notarization, and updates | Beta | 11 |
| 21 | Basic Settings, "Remove Phin…", and the app icon | Beta | 13, 16, 19 |
| 22 | Beta acceptance and pre-release | Beta | 14, 18, 20, 21 |

```mermaid
flowchart LR
  S01[01 Spike] --> S02[02 Closed lid] & S03[03 Recovery]
  S02 & S03 --> S04[04 Go or no-go] --> S05[05 Scaffold] --> S06[06 Menu session] --> S07[07 Status] --> S08[08 Timing]
  S06 --> S11[11 Helper]
  S08 --> S09[09 Safety] & S10[10 Sleep and pause] & S15[15 CLI]
  S09 & S11 --> S12[12 Lid closed] --> S13[13 Self-test]
  S10 & S13 --> S14[14 Hardware repeat]
  S15 --> S16[16 Approvals]
  S10 & S16 --> S17[17 Claude Code turns]
  S17 --> S18[18 Waiting] & S19[19 Installers]
  S11 --> S20[20 Signing and updates]
  S13 & S16 & S19 --> S21[21 Settings and removal]
  S14 & S18 & S20 & S21 --> S22[22 Beta]
```

**Critical path:** 01 → 02 → 04 → 05 → 06 → 07 → 08 → 09 → 12 → 13 → 14 → 22.
- Slice 03 runs alongside 02.
- Slice 11 can start as soon as 06 is done.
- Slices 15–19 and 20 run alongside the lid-closed lane.

## M0: prove lid-closed operation

Use the workspace MacBook. Record the original power values and a manual recovery path before the first change. This milestone decides go or no-go ([design spec M0](../261206-idea-and-design/phin-design-spec.md#m0--prove-lid-closed-operation)).

### 01 · Lid override spike with journal and restore

**What it delivers:** a minimal signed test app with a bundled root helper. The helper:
- applies the lid override (`pmset -a disablesleep`) and reads it back;
- saves the original values in an atomic, root-owned journal;
- restores those values and reads them back.

This is throwaway proof code, kept apart from the production targets.

**Blocked by:** none.

**Needs a person:** approve the helper in System Settings and enter the admin password.

- [ ] The original `disablesleep` and Low Power Mode values are recorded before any change, along with a written manual recovery command.
- [ ] Applying and then releasing the override changes and restores the setting, as shown by readback and by `pmset -g`.
- [ ] The helper refuses a client with a different code signature.
- [ ] An interrupted journal write never leaves a half-written journal, and root owns the journal.
- [ ] The report says whether `SMAppService` accepts the Apple Development signature. If it doesn't, the report records the workaround used, for M0 only.

### 02 · Closed-lid run with self-lock

**What it delivers:** proof that the Mac keeps working with the lid closed on battery, locks itself when the lid closes, and asks for the password when it reopens.

**Blocked by:** 01.

**Needs a person:** unplug the charger, close and open the lid, enter the password, change the password delay, and use Apple menu > Sleep.

- [ ] With macOS reporting Battery Power and no external display, a timestamped workload runs for 30 minutes with the lid closed, with no gaps. The built-in display turns off.
- [ ] When the lid closes, the app locks the session with the private lock call and confirms the lock within a few seconds. If confirmation is made to fail, the override is released and the Mac sleeps.
- [ ] Reopening the lid requires a password, including with a long password delay such as one hour. With self-lock turned off in a test build, the "Immediately" check through `sysadminctl -screenLock status` blocks lid-closed use.
- [ ] Releasing the override with the lid closed is followed by sleep. The report says whether macOS sleeps by itself or needs a sleep request.
- [ ] A real sleep is detected through the sleep and wake notifications and the gap between the continuous and absolute clocks. Test both the lid closing without the override and Apple menu > Sleep.
- [ ] Lid state is read without root: from `AppleClamshellState` at start, and from notifications after that.

### 03 · Failure and recovery drills

**What it delivers:** proof that the original settings always come back.

**Blocked by:** 01.

**Needs a person:** reboot, log out, and switch users.

- [ ] A normal stop restores the exact previous values, confirmed by readback.
- [ ] Killing the app restores the values within 10 seconds, and so does stopping its renewals.
- [ ] A restarted helper finishes a pending restoration. After a reboot with a pending journal, the settings are restored before the app starts.
- [ ] Locking the screen keeps the active account's override. Logging out or switching users releases it.

### 04 · Readings, comparison, and go/no-go

**What it delivers:** the M0 report and the go/no-go decision.

**Blocked by:** 02, 03.

**Needs a person:** the maintainer makes the go/no-go call.

- [ ] Battery temperature is read from `AppleSmartBatteryPack` → `BatteryData` → `Temperature`, and its units (hundredths of °C) are confirmed against another reading.
- [ ] Closed-lid behavior on battery is compared with behavior on power. The report says whether the self-test has to run on battery.
- [ ] `M0-REPORT.md` in this folder records the model, chip, macOS build, power source, and displays, and the outcome of every check in slices 01–04.
- [ ] The report records the go/no-go decision. On no-go, stop this plan and reopen the design.

## M1: scaffold

### 05 · Production scaffold and CI

**What it delivers:** a repository where a clean checkout builds the engine, CLI, app, and helper, both locally and in CI.

**Blocked by:** 04 (a go decision).

- [ ] Rust is installed through rustup with a pinned toolchain, and XcodeGen is pinned to a version. The README documents both.
- [ ] A Cargo workspace holds the engine, the CLI, and the FFI layer.
- [ ] An XcodeGen project generates the app and helper targets. Builds are arm64 only, with a macOS 14 deployment target.
- [ ] Development uses provisional bundle identifiers; slice 20 fixes the final ones.
- [ ] The String Catalog exists, and the first user-facing strings go through it.
- [ ] CI runs the Rust tests and the Xcode build on a macOS runner for every PR.

## M2: first path through menu, engine, and CLI

### 06 · One-hour session from the menu

**What it delivers:** the first end-to-end path. It runs from the welcome popover and menu, through the engine over UniFFI, to an IOKit assertion, and shows the confirmed state on screen.

**Blocked by:** 05.

- [ ] On a clean install, "Keep awake for 1 hour" starts a session with no admin prompt, and `pmset -g assertions` shows an assertion named "Phin: …".
- [ ] "Stop keeping awake" removes the assertion, and so does the end of the hour.
- [ ] "Your Mac is awake" appears only after the assertion is confirmed. An injected assertion failure shows in the menu, and the session doesn't claim to be active.
- [ ] The menu says "Keep the lid open", because lid-closed mode isn't set up yet.
- [ ] The menu bar shows the empty glass when Phin is off. While it's brewing, it shows the glass and a pill with the time left, as `HH:MM` rounded up.
- [ ] Engine tests cover start, stop, and expiry with a fake clock.

### 07 · `phin status` over the socket

**What it delivers:** the socket server, the peer check, and the first CLI command, which reads the same snapshot as the menu.

**Blocked by:** 06.

- [ ] The socket is created with mode `0600` in a private directory, and a connection from another user is rejected.
- [ ] `phin status` and `phin status --json` match the menu during start, stop, and expiry. The JSON follows [design spec §7.2](../261206-idea-and-design/phin-design-spec.md#72-json) for every field that exists so far.
- [ ] `phin status --watch` prints each change.
- [ ] `phin version` works.
- [ ] Golden tests cover the output.

## M3: shared session and safety behavior

### 08 · Durations, caps, grace, and end actions

**What it delivers:** the timing rules, from the duration picker to what happens when the last session ends.

**Blocked by:** 07.

- [ ] The picker offers 30 minutes, 1 hour, 2 hours, and No timer. "+30 min" extends a timed session the user started.
- [ ] Overlapping sessions share one awake period. The general cap defaults to 12 hours, and No limit is allowed only on power. A 60-second warning comes before the cap, and neither refreshes nor "+30 min" can go past it.
- [ ] When the last session ends on its own, the confirmed power effect is held for up to three minutes. Clicked stops, "Sleep now", and safety stops skip this grace period.
- [ ] The end actions work on hardware: sleep as usual, lock the screen, and sleep now. "Sleep now" works without the helper, and the method is recorded.
- [ ] "Keep the screen on" holds the display assertion for sessions the user starts, only while the lid is open.
- [ ] The glass levels and the pill follow [design spec §6.8](../261206-idea-and-design/phin-design-spec.md#68-menu-bar-countdown) for timed, untimed, and grace states, with a still drop while brewing. Untimed states show `∞` and "Stops by {time} at the latest", or "Until you stop it".
- [ ] Deadlines use the continuous clock. Engine tests cover a time jump across sleep and wake, a refresh at the cap, and `--until` crossing midnight.

### 09 · Lid-open safety limits and warnings

**What it delivers:** the lid-open safety limits, with warnings and reasons in both the menu and the CLI.

**Blocked by:** 08.

- [ ] Fact sources deliver power source, battery level, thermal state, and Low Power Mode as events. When macOS reports battery temperature, it is sampled every 60 seconds, and only during a session.
- [ ] Each of these limits warns 60 seconds ahead and then stops:
  - battery floor (20%);
  - heat (Hot, held for three minutes);
  - battery temperature (45 °C, held for three minutes).

  Without the helper, a heat warning starts right away.
- [ ] A warning ends if its condition clears in time. Once notifications are allowed, a notification announces a coming safety stop and the stop itself.
- [ ] After a stop, the idle menu shows its reason, and so does `last_stop` in `phin status --json`. A coming stop shows as `stopping`.
- [ ] Starting is refused, with the reason, when a limit already applies.
- [ ] Engine tests cover each limit, warning recovery, a missed reading, and a stale effect result that arrives after a stop.
- [ ] A hidden panel in debug builds can simulate low battery, heat, and a missing reading on real hardware. Release builds don't include it.

### 10 · Real sleep, pause, log, and recovery

**What it delivers:** how Phin behaves around a real sleep, a stop-everything, and a restart.

**Blocked by:** 08.

- [ ] A real sleep ends the user's own sessions. On wake, the menu shows "Stopped: your Mac went to sleep" with a way to start again, and the time limits start over from zero.
- [ ] Engine tests show that an agent session survives a real sleep while its process is alive and within its limits.
- [ ] "Stop keeping awake" ends everything, skips grace, and pauses automatic requests. The menu shows "Agents paused until your Mac sleeps" with "Resume". The pause lifts after an actual sleep, on "Resume", or when the user starts a session.
- [ ] Settings and sessions are saved atomically in versioned files. After an app restart in the same boot, sessions continue with their original deadlines. After a reboot, saved sessions end.
- [ ] The local log records starts, stops, and reasons, up to seven days or 1 MB.

## M4: production lid-closed mode

### 11 · Approved helper with grants and restoration

**What it delivers:** the production helper, the setup flow that approves it, and grants that can't outlive the app.

**Blocked by:** 06.

**Needs a person:** approve the helper in System Settings.

- [ ] "Set up…" opens the setup view. "Continue to approval" opens the macOS approval. "Not now" goes back, and any lid-open session continues.
- [ ] On every connection, the helper checks the caller's code signature and that the caller's user owns the active desktop session.
- [ ] Each grant is bound to its connection, renews while it's needed, and expires on its own. Killing the app restores the setting within 10 seconds.
- [ ] Every write is read back, and the journal is atomic and root-owned. At boot and on relaunch, the helper finishes any pending restoration before it accepts a grant.
- [ ] The helper can set and restore Low Power Mode, and "sleep now" works through it.
- [ ] The app and helper exchange versions. After an update, a helper with a different version restores first and is then replaced. Record whether replacing it needs approval again.

### 12 · Lid-closed sessions with self-lock and stricter limits

**What it delivers:** real lid-closed sessions, with the lock and the stricter limits.

**Blocked by:** 09, 11.

**Needs a person:** close and open the lid, plug and unplug the charger, and connect an external display.

- [ ] Eligibility is checked as in [design spec §6.4](../261206-idea-and-design/phin-design-spec.md#64-lid-closed-mode-macos), step 1. The menu says "You can close the lid" only after the helper confirms the override. Otherwise it says "Keep the lid open", with the reason and an action when one exists.
- [ ] When the lid closes, the app locks the Mac and confirms the lock. If it can't confirm, the override is released and the Mac sleeps. The built-in display turns off.
- [ ] With an external display connected, Phin releases its override and macOS handles the lid.
- [ ] With charger-only mode on, losing power with the lid closed restores normal sleep and then requests sleep.
- [ ] The lid-closed limits apply: a 30% battery floor, Warm, and at most 4 hours of lid-closed time on battery. Opening the lid or plugging in pauses the 4-hour count.
- [ ] With the lid closed on battery, Low Power Mode turns on. Afterwards, Phin turns it off only if it still has the value Phin set.
- [ ] When the last session ends with the lid closed and no external display, the settings are restored and the Mac sleeps, whatever the end action.
- [ ] Engine tests show that an inherited lid preference falls back to a confirmed lid-open session, and that an explicit lid-closed request comes back as unavailable.

### 13 · Self-test, tested versions, and update checks

**What it delivers:** the one-minute self-test, and the rules that keep lid-closed mode off where it isn't proven.

**Blocked by:** 12.

**Needs a person:** close and reopen the lid during the self-test.

- [ ] The self-test asks the user to close the lid for about 30 seconds and then reopen it. It passes only if the Mac never slept, the screen was locked at reopen, and readback shows the settings restored. It checks the lock whatever the lock setting is.
- [ ] A pass shows "Lid-closed mode works on this Mac."
- [ ] A fail shows what failed and keeps lid-open use. It offers "Share result", which opens a prefilled GitHub issue with the Mac model, chip, macOS build, and result. Nothing is sent unless the user submits the issue.
- [ ] Results are kept per macOS major version. On an untested version, the menu shows "Lid-closed mode isn't available on macOS {version} yet."
- [ ] After a minor update, a silent check runs before the next lid-closed session: apply, read back, restore, read back.
- [ ] After a major update, lid-closed mode stays off until a release marks that version tested.
- [ ] Tests fake the macOS version to cover both update cases.
- [ ] Notification permission is requested here or at hook installation, whichever comes first, and never at first launch.

### 14 · Lid-closed failure handling and hardware repeat

**What it delivers:** proof that the production build is as safe as the M0 spike.

**Blocked by:** 10, 13.

**Needs a person:** the full hardware checklist: lid, charger, display, reboot, logout, and switching users.

- [ ] Losing a required reading, or losing the helper's authority, releases the override at once and shows which check failed. A lid-open session continues only if the request allowed it and the checks pass.
- [ ] Logging out or switching users releases the override. The same user's screen lock doesn't.
- [ ] After an app crash or hang, the settings are restored within 10 seconds. After a reboot with a pending journal, they are restored before the app starts.
- [ ] Battery and heat warnings work with the lid closed and stop being warnings if the condition clears in time. Use the debug panel where real conditions can't be produced.
- [ ] The M0 checklist passes again on the production build. The results go into `M0-REPORT.md` as the M4 repeat.

## M5: Claude Code end to end

### 15 · `phin on`, `off`, and `run` with verified callers

**What it delivers:** the full CLI for people and scripts, with verified callers and per-caller policy in the engine.

**Blocked by:** 08.

- [ ] `on`, `off`, and `run` follow [design spec §7](../261206-idea-and-design/phin-design-spec.md#7-cli-phin), with durations, `--until`, `--reason`, `--lid` and `--no-lid`, `--id`, `--pid`, `--wait`, and `--json`.
- [ ] Callers are identified from the socket peer and up to 16 parent processes, with process start identity. Recognized agents are matched by name. Other callers are named after the nearest app in their ancestry.
- [ ] The engine enforces the policy:
  - Always allow, Ask me first, or Never;
  - a time limit per caller;
  - "Allow agent requests";
  - a reason required for recognized agents (exit 2 without one) and optional for others.

  Until slice 16, Ask me first can only time out (exit 4).
- [ ] `phin on` without `--for` lasts one hour, and `phin run` lasts until its command exits. Both stop at the caller's time limit.
- [ ] `phin run` always runs the command and returns its exit code. If Phin is unavailable or says no, it prints one warning.
- [ ] Exit codes match [design spec §7.1](../261206-idea-and-design/phin-design-spec.md#71-exit-codes). That includes 5 for an unavailable `--lid` request, and 5 inside `sandbox-exec` with a no-network profile.
- [ ] Interactive commands start the app and wait up to five seconds for the socket.
- [ ] `phin doctor` reports the app, helper, socket, hooks, and settings.
- [ ] Golden tests cover output and exit codes. Process-tree fixtures cover caller recognition, including a reused PID.

### 16 · Approvals and the AI agents tab

**What it delivers:** the approval panel and its notification, and the AI agents tab.

**Blocked by:** 15.

- [ ] A request that needs approval shows the panel under the menu bar icon, plus a notification with the same actions:
  - "Allow this time";
  - "Always allow {agent}" for recognized agents, or "Always allow apps and scripts" for everything else;
  - "Don't allow", which gives the caller exit 3.
- [ ] For other apps and scripts, the panel names the app the request came from. It quotes the reason, or the command for `phin run` without one.
- [ ] A recognized agent's request waits `--wait` seconds, 30 by default, and then exits 4. The user can still approve it within five minutes while its process lives.
- [ ] Any other caller's request expires when the caller disconnects or its wait ends.
- [ ] The AI agents tab shows "Other apps and scripts" first, then a row with permission and time limit for each agent that has asked. "Allow agent requests" and "Let agents use lid-closed mode" both work.
- [ ] Approvals and policy changes come only from the app, never through the socket.

### 17 · Claude Code turn sessions from hooks

**What it delivers:** Claude Code keeping the Mac awake through its hooks, one turn at a time.

**Blocked by:** 10, 16.

**Needs a person:** run real Claude Code sessions. Add the hook entries by hand until slice 19 ships the installer.

- [ ] Real payloads for the installed Claude Code version are captured with only the allowed fields kept, and stored as test fixtures.
- [ ] `phin hook claude-code` prints nothing, always exits 0, stays under 200 ms, and does nothing when the app isn't running.
- [ ] It acts only when the verified host is Claude Code. The same hook run by another host, such as a simulated Grok Build, does nothing.
- [ ] `UserPromptSubmit` with both `session_id` and `prompt_id` starts or refreshes a turn session, and ends earlier turns in that Claude session. Without `prompt_id`, it starts nothing.
- [ ] `Stop` ends the turn unless background tasks remain. `Interrupt` (Esc) ends it. `SessionEnd` ends that Claude session's turns, and so does Claude Code exiting.
- [ ] A duplicate event can't revive a stopped session or reset its deadline. A late `Stop` from an older prompt doesn't end a newer turn.
- [ ] The menu lists up to three agent rows, newest first, labeled "{repo} · {worktree}", or just the repo name when the two are the same. More sessions go under "Show all ({n})". "Stop Claude Code" ends only that row's session.
- [ ] Agent sessions never hold the display assertion. While automatic requests are paused, they're denied with exit 3.
- [ ] Hooks reach the socket with Claude Code's sandbox on.

### 18 · Waiting for you

**What it delivers:** the 10-minute limit for an agent that's waiting on the user.

**Blocked by:** 17.

**Needs a person:** trigger a real permission prompt in Claude Code and leave it unanswered.

- [ ] `Notification` with `permission_prompt` starts a 10-minute wait. `PostToolUse` or a new prompt clears it.
- [ ] When the wait runs out, the session ends with `waiting_for_you`, a notification says so, and the Mac can sleep. A later event can start a new session.
- [ ] The row shows "Waiting for you". The pill counts the wait down in orange when the wait ends last.
- [ ] `phin status --json` shows the session as `waiting`, with `waiting_ends_at`.
- [ ] VoiceOver announces "Waiting for you".

### 19 · CLI install and the Claude Code hook installer

**What it delivers:** one switch or one command that installs or removes Phin's Claude Code hooks safely. It also installs the `phin` command the hooks call.

**Blocked by:** 17.

- [ ] "Install CLI" links the `phin` command for DMG installs. It needs admin approval and stays separate from the power helper. The hooks switch offers it first when the link is missing.
- [ ] The Automation switch and `phin hooks install|uninstall claude-code` do the same thing and show the same status. A clean install has the hooks off.
- [ ] Installation is offered only for Claude Code versions the recorded payloads cover. Other versions get a clear message.
- [ ] Install backs up the settings file and merges the entries from [design spec §8.1](../261206-idea-and-design/phin-design-spec.md#81-claude-code-hooks) next to existing hooks. It is safe to run twice, and it uses the guarded command with the absolute path of the `phin` link.
- [ ] Installing sets Claude Code to Always allow, adds its row, and asks for notification permission if Phin hasn't asked yet.
- [ ] Uninstall removes only Phin's entries.
- [ ] Fixture tests cover an empty file, a file with another tool's hooks, a malformed file, and a file with an existing Phin install.
- [ ] With `phin` removed, the hook command does nothing, and Claude Code carries on unaffected.
- [ ] `phin doctor` reports whether the hooks are installed and up to date.

## Beta release

### 20 · Signing, notarization, and updates

**What it delivers:** signed, notarized, auto-updating builds from CI. This is built early so that any signing problems with the helper show up well before the beta.

**Blocked by:** 11.

**Needs a person:**
- create the Developer ID Application certificate;
- store the signing and notarization credentials and the Sparkle private key as CI secrets;
- decide the final bundle identifiers and the appcast URL;
- decide whether to claim the `phin-app` GitHub organization first. Until then, releases come from the current repository.

- [ ] The app, helper, and CLI are signed with Developer ID and the hardened runtime. The DMG is notarized and stapled, and Gatekeeper opens it on a Mac that has never run Phin.
- [ ] A tag builds a GitHub pre-release and publishes it with an EdDSA-signed Sparkle beta appcast.
- [ ] One beta build updates to the next through Sparkle, helper included, using the version handshake from slice 11.
- [ ] About has "Check for updates" and "Install updates automatically".
- [ ] The final identifiers are documented and used everywhere.

### 21 · Basic Settings, "Remove Phin…", and the app icon

**What it delivers:** the rest of the beta's Settings, clean removal, and the real app icon.

**Blocked by:** 13, 16, 19.

- [ ] The Settings window has the beta controls listed in the [spec](SPEC.md#beta-scope). They use the design spec defaults and are kept across restarts.
- [ ] "Open Phin when I log in" is on after the first launch and can be turned off.
- [ ] "Remove Phin…" asks for confirmation, then does these steps in order, and says what it did:
  1. restores the power settings;
  2. removes Phin's hook entries;
  3. unregisters the helper.
- [ ] The app icon is built in Icon Composer from [design spec Appendix A](../261206-idea-and-design/phin-design-spec.md#appendix-a-app-icon-and-menu-bar-glyph), in its Default, Dark, Clear, and Tinted looks.
- [ ] "Report a problem" opens the GitHub issues page.

### 22 · Beta acceptance and pre-release

**What it delivers:** the public beta.

**Blocked by:** 14, 18, 20, 21.

**Needs a person:** the acceptance walkthrough, the hardware repeat on the signed build, and the decision to publish.

- [ ] The [§4.7 scenarios](../261206-idea-and-design/phin-design-spec.md#47-experience-acceptance) that apply to the beta pass on the signed build. The walkthrough is in English and covers the keyboard, VoiceOver, light and dark appearance, and Reduce Transparency.
- [ ] The hardware checklist passes on the signed build.
- [ ] Claude Code works end to end on every supported version:
  - a prompt starts a session;
  - Esc ends it;
  - a background task holds it;
  - a permission prompt ends it after 10 minutes;
  - another host's hook does nothing.
- [ ] Hook latency, idle CPU, and idle memory are measured and recorded against [design spec §12](../261206-idea-and-design/phin-design-spec.md#12-performance-budget). The formal sign-off is in 1.0.
- [ ] Release notes list the tested macOS versions, the supported Claude Code versions, the known limits, and how to share self-test results.
- [ ] The pre-release is published, and updating from it to a test build works.

## Beta exit criteria

The beta is roughly 80% production-ready for Claude Code when all of these hold:

- Lid-closed mode passes the hardware checklist on the signed build, and settings are restored after a crash, a hang, lost renewals, and a reboot.
- Every safety limit stops on time, warns 60 seconds ahead, and shows its reason in the menu and in `phin status`.
- Claude Code turns, interrupts, background tasks, and permission waits work as specified on every supported version. The hooks stay silent and under 200 ms.
- Approvals, permissions, and the pause work for Claude Code and for other apps and scripts.
- Installing, updating, and removing Phin leave the Mac and other tools' hooks as they were.

## After the beta

Each of these becomes its own feature folder when it starts. The first two can run in parallel.

1. **The agent harness and Codex** ([design spec M7](../261206-idea-and-design/phin-design-spec.md#m7--extract-the-agent-harness-and-add-codex)). Extract the adapter interface from the Claude Code module, turn the payload replay into the conformance suite, then add Codex.
2. **The rest of the everyday app** ([M6](../261206-idea-and-design/phin-design-spec.md#m6--complete-the-everyday-app-and-settings)). The designed Settings window, Vietnamese, the drip animation, and the menu bar switches.
3. **Performance sign-off and 1.0** ([M8](../261206-idea-and-design/phin-design-spec.md#m8--verify-performance) and [M9](../261206-idea-and-design/phin-design-spec.md#m9--package-and-release-10)). Measurements, the Homebrew cask, and the stable channel.
