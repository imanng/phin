# Phin public beta, Claude Code first: spec

| | |
|---|---|
| Status | Draft for review · 12 Dec 2026 |
| Plan | [PLAN.md](PLAN.md) |
| Product spec | [Phin design spec v1.1](../261206-idea-and-design/phin-design-spec.md) and its [decision log](../261206-idea-and-design/phin-design-spec.md#20-decision-log) |
| Idea | [Phin idea](../261206-idea-and-design/phin-idea.md) |
| Covers | Design spec milestones [M0–M5](../261206-idea-and-design/phin-design-spec.md#16-implementation-plan), plus the release work a public beta needs |

This spec covers the first target from the design review: Phin for Claude Code on Apple Silicon MacBooks, shipped as a signed public beta. The aim is roughly 80% production-ready for that one agent on that one platform. The agent harness, Codex, and the rest of 1.0 follow as separate features.

**Which document wins.** The design spec owns product behavior and exact copy. This spec owns the beta's scope and its implementation and testing decisions. The [plan](PLAN.md) owns the order of work. Where this spec says nothing, follow the design spec.

## Problem Statement

People who run Claude Code on a MacBook leave it working for an hour or more, often in several sessions at once. When they close the lid, the Mac goes to sleep and the work stops halfway. `caffeinate` only prevents idle sleep, so it doesn't help, and the best-known app for this, Amphetamine, is closed source. So they keep the lid open and can't put the laptop away while an agent works.

The opposite problem is just as real. A keep-awake they forget about holds the Mac awake long after the work is done, or while Claude Code sits on a permission prompt waiting for them. With the lid closed, that drains the battery, can make the Mac hot, and leaves it unlocked.

They want the Mac awake exactly while Claude Code is working, lid open or closed, inside limits they trust, and asleep again as soon as the work is done or is waiting on them. They want to see who is keeping the Mac awake and why, and to stop everything with one click.

## Solution

Phin is a small menu bar app with a command-line tool. In the beta:

- **One click, no setup.** "Keep awake for 1 hour" works on first launch with the lid open, with no admin prompt.
- **Lid closed, once proven.** On macOS 27, lid-closed mode turns on after a one-time macOS approval and a one-minute self-test on the user's own Mac. When the lid closes, Phin locks the Mac and checks that it's locked. The menu says "You can close the lid" only when Phin has confirmed all of this.
- **Safety by default.** Limits are on from the start and stricter with the lid closed: battery floor, heat, battery temperature when macOS reports it, maximum time, and Low Power Mode on battery. Phin warns 60 seconds before a safety stop and always puts the sleep settings back, even after a crash or a reboot.
- **Claude Code, hands-free.** Turning on the Claude Code hooks in Settings counts as approval. From then on, each prompt keeps the Mac awake until Claude Code finishes, the user interrupts it, or it has waited 10 minutes for permission.
- **A CLI for people and scripts.** `phin on`, `phin off`, `phin run` and `phin status`. The first request from an app or script asks the user and names the app it came from.
- **A real release.** A signed, notarized GitHub pre-release with automatic updates, in English, with a basic Settings window and a clean "Remove Phin…".

**What 80% production-ready means.** Everything a Claude Code user touches in the beta is built to release quality: safe lid-closed operation and restoration, the safety limits, the CLI, the hooks, approvals, signed updates, and clean removal. The remaining 20% is breadth and polish for 1.0: the designed Settings window and Vietnamese, the agent harness and Codex, performance sign-off, the Homebrew cask, and the stable update channel.

## User Stories

The actors are a **Claude Code user** (the launch audience), a **Mac user** (anyone using the menu), a **script author** (uses `phin` from Terminal or scripts), a **beta tester**, and the **maintainer**.

**First run and the menu**

1. As a Mac user, I want to keep my Mac awake for an hour with one click on first launch, so that I can use Phin before learning anything about it.
2. As a Mac user, I want the first launch to show me where Phin lives in the menu bar, so that I can find it again.
3. As a Mac user, I want to choose 30 minutes, 1 hour, 2 hours, or No timer from the main button, so that the session fits my task.
4. As a Mac user, I want to see the time left in the menu and next to the menu bar icon, so that I know when my Mac can sleep again.
5. As a Mac user, I want to add 30 minutes to a session I started, so that I can extend it without starting over.
6. As a Mac user, I want one "Stop keeping awake" action that ends everything at once, so that my Mac can sleep right away.
7. As a Mac user, I want the menu bar icon to show whether Phin is keeping my Mac awake, so that I can tell without opening the menu.
8. As a Mac user, I want the menu bar to show `∞`, and the menu to say when Phin will stop at the latest, while something has no end time, so that I still know the worst case.
9. As a Mac user, I want the screen to stay on during a session I started with the lid open, so that a presentation or video isn't interrupted.
10. As a Mac user, I want to choose what happens when the last session ends (sleep as usual, lock the screen, or sleep now), so that the ending fits how I work.
11. As a Mac user, I want a short grace period after a session ends on its own, so that my Mac doesn't doze off between two back-to-back tasks.
12. As a Mac user, I want a stop I click to skip the grace period, so that stop means stop.
13. As a Mac user, I want to see why Phin last stopped, so that I understand what happened while I was away.

**Setting up lid-closed mode**

14. As a Claude Code user, I want to set up lid-closed mode only when I choose to, so that the first launch never asks for admin approval.
15. As a Claude Code user, I want Phin to explain the one-time macOS approval before asking for it, so that I know why it's needed.
16. As a Claude Code user, I want a one-minute self-test that proves lid-closed mode works on my Mac, so that I can trust "You can close the lid".
17. As a Claude Code user, I want a failed self-test to tell me what failed while lid-open use keeps working, so that I'm never stuck.
18. As a beta tester, I want to share my self-test result as a prefilled GitHub issue that I submit myself, so that the maintainer learns which Macs work without anything being sent automatically.
19. As a Mac user on a macOS version Phin hasn't tested, I want Phin to say lid-closed mode isn't available yet and still keep the Mac awake with the lid open, so that the app still helps.
20. As a Claude Code user, I want Phin to recheck lid-closed mode after a macOS update, so that an update can't silently break it.

**Working with the lid closed**

21. As a Claude Code user, I want to close the lid and have Claude Code keep working, so that I can put my MacBook away while the agent runs.
22. As a Claude Code user, I want Phin to lock my Mac when I close the lid and confirm the lock, so that nobody can use my Mac unlocked.
23. As a Claude Code user, I want Phin to give up lid-closed mode and let the Mac sleep if it can't confirm the lock, so that safety never depends on luck.
24. As a Claude Code user, I want the built-in display off while the lid is closed, so that it doesn't waste power or add heat.
25. As a Mac user with an external display, I want macOS to handle the lid as usual, so that clamshell mode keeps working.
26. As a Claude Code user, I want an option to allow lid-closed use only while plugged in, so that I never drain the battery with the lid closed.
27. As a Claude Code user, I want my original sleep settings put back exactly when Phin stops, even after a crash or a reboot, so that Phin never leaves my Mac unable to sleep.
28. As a Claude Code user, I want the Mac to sleep when the last session ends with the lid closed, so that it doesn't stay awake in my bag.
29. As a Claude Code user, I want lid-closed mode released when I log out or switch users, so that another account never inherits it.

**Safety**

30. As a Mac user, I want Phin to stop at a battery floor (20%, or 30% with the lid closed), so that I always have charge left.
31. As a Mac user, I want Phin to try Low Power Mode and then stop when the Mac gets too hot (Hot, or Warm with the lid closed), so that heat never builds up.
32. As a Mac user, I want Phin to stop when the battery passes 45 °C, whenever macOS reports its temperature, so that the battery stays healthy.
33. As a Mac user, I want a maximum awake time (12 hours, or 4 hours of lid-closed time on battery), so that a forgotten session ends on its own.
34. As a Mac user, I want Low Power Mode on while the lid is closed on battery, and turned back off afterwards unless I changed it, so that sessions last longer without changing my settings for good.
35. As a Mac user, I want a 60-second warning with the reason before a safety stop, so that I can plug in or save my work.
36. As a Mac user, I want Phin to release lid-closed mode immediately when it loses a reading it needs, so that it never runs blind.
37. As a Mac user, I want to adjust each safety limit in Settings, so that the limits fit my Mac and my habits.
38. As a Mac user, I want agents and scripts to be unable to go past my limits, so that my limits always win.
39. As a Mac user, I want my own sessions to end if the Mac really goes to sleep, with the menu saying so, so that I'm not surprised later.

**Claude Code**

40. As a Claude Code user, I want to add Phin's hooks with one switch in Settings, so that I never edit configuration files by hand.
41. As a Claude Code user, I want adding the hooks to count as my approval for Claude Code, so that I'm not asked on every prompt.
42. As a Claude Code user, I want my Mac kept awake from the moment I send a prompt until Claude Code finishes that turn, so that work never stops halfway.
43. As a Claude Code user, I want pressing Esc to end that turn's session, so that an interrupted agent doesn't keep my Mac awake.
44. As a Claude Code user, I want the session held while Claude Code still has background tasks running, so that long background work can finish.
45. As a Claude Code user, I want Phin to let my Mac sleep, and tell me, after Claude Code has waited 10 minutes for my permission, so that a stuck agent doesn't drain my battery.
46. As a Claude Code user, I want the menu to show "Waiting for you", with an orange countdown when that wait is what's left, so that I know I'm the one holding things up.
47. As a Claude Code user, I want each session listed by project, as "repo · worktree", with up to three shown and the rest under "Show all", so that I can tell parallel agents apart.
48. As a Claude Code user, I want to stop one session from the menu without stopping the others, so that I stay in control of each task.
49. As a Claude Code user, I want the hooks to be silent and fast, so that they never slow down or clutter Claude Code.
50. As a Claude Code user, I want Phin's hooks added next to my existing hooks, such as Orca's, without changing them, so that my setup keeps working.
51. As a Claude Code user, I want the hooks to do nothing once Phin is removed, so that removing Phin never breaks Claude Code.
52. As a Claude Code user, I want Claude hooks run by other apps, such as Grok Build, to be ignored, so that only Claude Code controls its sessions.
53. As a Claude Code user, I want "Stop keeping awake" to keep agents from starting again until my Mac has slept or I choose Resume, so that a busy agent can't overrule me.
54. As a Claude Code user, I want an agent's session to carry on after my Mac wakes if Claude Code is still running, so that the rest of its work stays protected.
55. As a Claude Code user, I want agent sessions never to keep my screen on, so that the display can sleep while the agent works.
56. As a Claude Code user, I want a new prompt to replace the previous turn's session in the same Claude session, so that a missed stop event can't keep my Mac awake.

**Other apps and scripts**

57. As a script author, I want `phin on --for 2h` and `phin run -- <command>` to keep the Mac awake for my job, so that long jobs finish.
58. As a script author, I want the first request from Terminal or a script to ask me and name the app it came from, so that unknown software can't keep my Mac awake silently.
59. As a script author, I want "Always allow apps and scripts", so that my own scripts don't ask every time.
60. As a Mac user, I want to set Claude Code and "Other apps and scripts" to Always allow, Ask me first, or Never, each with a time limit, so that I decide who can keep my Mac awake and for how long.
61. As a Mac user, I want one switch that turns off all agent and script requests, so that I can shut them out quickly.
62. As a Mac user, I want to choose whether agents may use lid-closed mode, so that I decide when my Mac runs closed.
63. As a script author, I want `phin run` to return my command's exit code even when Phin is unavailable or says no, so that my scripts behave the same with or without Phin.
64. As a script author, I want documented exit codes and `--json` output, so that my scripts can react to what Phin did.
65. As a script author, I want `phin` run inside a sandboxed agent command to fail fast with a clear message, so that I know why it didn't work.
66. As a script author, I want `phin status --json` and `phin status --watch`, so that I can follow Phin from a terminal.
67. As a Mac user, I want `phin doctor` to check the app, the helper, the socket, the hooks, and the settings, so that I can fix setup problems myself.

**Install, update, remove, privacy**

68. As a beta tester, I want a signed, notarized download that opens without Gatekeeper warnings, so that I can trust it.
69. As a beta tester, I want automatic updates on the beta channel, so that I get fixes without reinstalling.
70. As a Mac user, I want "Remove Phin…" to restore my sleep settings, remove Phin's hooks, and unregister the helper, so that nothing is left behind.
71. As a Mac user, I want Phin to open at login, with a switch to turn that off, so that it's ready when my agents start.
72. As a Mac user who installed from the DMG, I want to install the `phin` command from Settings, so that the CLI works in Terminal.
73. As a Mac user, I want no telemetry and no network use except the update check, so that my work stays private.
74. As a Claude Code user, I want Phin to read only IDs, event names, and the project folder from hook data, never my prompts or transcripts, so that Phin never sees my code or conversations.

**Accessibility and lightness**

75. As a keyboard user, I want to start, stop, choose a duration, and move through Settings with the keyboard, so that I don't need a pointer.
76. As a VoiceOver user, I want lid status, safety warnings, and "Waiting for you" announced, so that I get the same information as everyone else.
77. As a Mac user, I want Phin to use almost no CPU or memory while idle, so that it doesn't cost me battery.

**Maintainer**

78. As the maintainer, I want a written go/no-go record from the hardware proof, so that we never build an app on a mechanism that doesn't work.
79. As the maintainer, I want CI to build, test, sign, notarize, and publish pre-releases from tags, so that releasing is repeatable.
80. As the maintainer, I want real Claude Code hook payloads recorded for each supported version, so that a change in Claude Code fails a test instead of a user's overnight run.
81. As the maintainer, I want a small local log of starts, stops, and reasons, so that bug reports have context.

## Implementation Decisions

### Beta scope

- **In:** design spec milestones M0–M5, on Apple Silicon only. Lid-open keep-awake on macOS 14 or later; lid-closed mode on macOS 27 only.
- **Pulled forward** so the beta can ship: Developer ID signing, notarization, and Sparkle on a beta channel (from M9); persisted Settings for the beta's controls, "Remove Phin…", and the app icon (from M6).
- **Basic Settings** is a plain native Settings window with standard tabs and the controls in the table below. The designed window (pill tabs, Liquid Glass treatment) comes in 1.0.
- **Menu bar item:** the glass levels, a still drop while brewing, and the countdown pill with its `∞`, waiting, and warning states. The drip animation and the two menu bar switches come in 1.0.
- **English only,** with every user-facing string in a String Catalog from the first commit, so Vietnamese is a translation and not a refactor.
- **Tested range:** the deployment target stays macOS 14, but the beta is verified only on macOS 27. Release notes say so.

| Tab | Controls in the beta |
|---|---|
| Safety | Lid-closed status with "Set up…"; Keep awake with the lid closed; Turn off the screen and lock; Allow lid-closed use only while plugged in; both battery floors; both heat limits; battery temperature; Stay awake for at most; Lid closed on battery, at most; Use Low Power Mode on battery |
| AI agents | Allow agent requests; Other apps and scripts; Claude Code (once it has asked or its hooks are on); Let agents use lid-closed mode |
| Automation | Command-line tool (its path, or "Install CLI" for DMG installs); Claude Code hooks |
| General | Open Phin when I log in; When a session ends; Keep the screen on |
| About | Version; Check for updates; Install updates automatically; Report a problem; Remove Phin… |

Defaults and meanings are in [design spec §4.2](../261206-idea-and-design/phin-design-spec.md#42-settings-what-each-control-does). Not in the beta: Language, Show time left in the menu bar, Animate the coffee drip, Codex hooks, and the About page's support links.

### Architecture

As in [design spec §9](../261206-idea-and-design/phin-design-spec.md#9-architecture):

- a Rust engine embedded in a Swift app through UniFFI;
- a root helper registered with `SMAppService.daemon` and reached over XPC with code-signing checks;
- a Rust `phin` CLI that talks JSON-RPC 2.0 to the app over a per-user Unix socket.

Everything is built for arm64 only.

### Modules

The engine is the deep module: it holds all policy behind a small interface. The other modules are thin. They turn the outside world into engine inputs, or turn engine effects into actions.

1. **Session engine** (Rust core). It owns:
   - sessions, owners, and binding;
   - approvals and per-caller policy;
   - safety limits;
   - deadlines on the continuous clock;
   - the awake period and its caps;
   - grace and end actions;
   - the pause after "Stop keeping awake";
   - real-sleep handling;
   - turn sessions and waiting for you;
   - the status snapshot.

   It does no I/O. The clocks, storage, and platform enter through ports, so tests can supply fakes. Its interface:
   - **Commands in:** start, stop, stop all, extend by 30 minutes, approve, deny, change settings, resume automatic requests. Six turn operations: turn started, activity, waiting for you, turn ended (with a background-work flag), interrupted, and session ended.
   - **Facts in:** power source, battery level, battery temperature (optional), thermal state, Low Power Mode, lid state, external display, screen locked, sleep and wake, process exit, helper state, self-test result, macOS version, and desktop session changes.
   - **Effect results in:** whether each requested effect succeeded.
   - **Effects out:**
     - hold or release the idle-sleep and display assertions;
     - acquire, renew, or release the lid override;
     - set or restore Low Power Mode;
     - lock the screen and confirm the lock;
     - turn the display off, or sleep now;
     - notify, or show an approval request;
     - save state and append to the log.
   - **Snapshot out:** what the menu, `phin status`, and notifications show.

   The turn operations are agent-neutral because they are session rules, not Claude Code rules. Anything that knows about Claude Code specifically stays in module 5.
2. **Caller socket server** (Rust, running inside the app).
   - A JSON-RPC 2.0 dispatcher, one JSON message per line, on a per-user socket with mode `0600` in a private directory.
   - Methods: `session.start`, `session.stop`, `session.list`, `hook.event`, `status.get`, and `status.subscribe`.
   - Approvals and settings changes never come through the socket; they come only from the app.
3. **Caller identity** (Rust).
   - Reads the peer UID and PID from the socket and walks up to 16 parent processes.
   - Records each process's start identity, so a reused PID can't inherit a session.
   - Recognizes known agents by executable name.
   - Finds the nearest app in the ancestry, such as Terminal or iTerm2, for the "Other apps and scripts" panel.
4. **CLI** (Rust, no async runtime).
   - A thin client for `on`, `off`, `run`, `status`, `hook`, `hooks`, `doctor`, and `version`, with the flags, exit codes, and JSON of [design spec §7](../261206-idea-and-design/phin-design-spec.md#7-cli-phin).
   - Interactive commands start the app in the background and wait up to five seconds for the socket.
   - In the beta, `hook` and `hooks` accept only `claude-code`.
5. **Claude Code integration** (Rust). One module, with no plugin interface yet.
   - **Hook handler** (`phin hook claude-code`). Reads the event from stdin and keeps only the allowed fields. Checks that the verified host is Claude Code, maps the event to a turn operation, and sends it to the app with a short deadline. Prints nothing, always exits 0, and does nothing if the app isn't running.
   - **Installer** (`phin hooks install|uninstall claude-code` and the Automation switch). Edits `~/.claude/settings.json`: checks the Claude Code version, makes a backup, and merges Phin's entries next to existing ones. Safe to run twice. Every entry uses the guarded command, and uninstall removes only Phin's entries.
   - **Event mapping**, from [design spec §8.1](../261206-idea-and-design/phin-design-spec.md#81-claude-code-hooks):

     | Claude Code event | Turn operation |
     |---|---|
     | `UserPromptSubmit` | Turn started. Also clears waiting and supersedes earlier turns. |
     | `Stop` | Turn ended, held while `background_tasks` isn't empty. |
     | `Interrupt` | Interrupted. |
     | `Notification` with `permission_prompt` | Waiting for you. |
     | `PostToolUse` | Activity. |
     | `SessionEnd` | Session ended. |

   The agent harness (design spec M7, a later feature) turns this module's shape into an adapter interface.
6. **macOS host** (Swift and SwiftUI). It covers:
   - the app lifecycle and login item;
   - the menu bar item;
   - the welcome, menu, setup, self-test, and approval panel views;
   - the Settings window, including "Install CLI", which needs admin approval and stays separate from the power helper;
   - notifications with actions;
   - platform fact sources;
   - effect executors: assertions, self-lock with confirmation, display off, sleep;
   - the UniFFI bridge and Sparkle.

   It renders the engine snapshot and keeps no policy of its own.
7. **Power helper** (Swift, root LaunchDaemon).
   - **XPC operations:**
     - acquire, renew, release, and status for the lid override;
     - set and restore Low Power Mode;
     - sleep now;
     - the post-update check: apply, read back, restore.
   - **Access checks:** the caller's code signature, and that the caller's UID owns the active desktop session.
   - **Grants:** bound to the connection, with an expiry the helper enforces itself.
   - **Recovery:** an atomic, root-owned journal and a readback after every write. It recovers at boot and restores before it is unregistered.
   - **Limits:** only fixed operations, each with a fixed argument shape.
8. **Lid readiness** (Swift host; the engine keeps the results).
   - Runs the self-test and keeps its result per Mac and per macOS major version.
   - Builds the prefilled GitHub issue for "Share result".
   - Holds the list of macOS versions this release has tested.
   - Runs the checks after minor and major macOS updates.
9. **Persistence** (Rust, through the storage port). All writes are atomic:
   - a versioned settings file, validated on load;
   - a session snapshot for recovery within the same boot;
   - the local log, capped at seven days or 1 MB.

   The helper's journal belongs to the helper, not to this module.
10. **Release pipeline** (CI). Builds and tests every PR. On a tag, it:
    - signs the app, helper, and CLI with Developer ID and the hardened runtime;
    - notarizes and staples the DMG;
    - updates the EdDSA-signed Sparkle beta appcast;
    - publishes a GitHub pre-release.

### Behavior the beta must match

Follow the design spec for each item below. The list points to where each rule lives; it doesn't restate them.

- Concepts, session lifecycle, stop conditions, and the pause: [§5](../261206-idea-and-design/phin-design-spec.md#5-concepts), [§6.1](../261206-idea-and-design/phin-design-spec.md#61-session-lifecycle), [§6.2](../261206-idea-and-design/phin-design-spec.md#62-stop-conditions).
- Safety limits, warnings, real sleep, and missing readings: [§6.3](../261206-idea-and-design/phin-design-spec.md#63-safety-limits-user-editable-agents-cannot-exceed-them).
- Lid-closed mode: eligibility, the self-test, update checks, the override, the lock, lid handling, and restoration: [§6.4](../261206-idea-and-design/phin-design-spec.md#64-lid-closed-mode-macos).
- Callers, permissions, reasons, and waiting for you: [§6.5](../261206-idea-and-design/phin-design-spec.md#65-agents).
- Notifications: [§6.7](../261206-idea-and-design/phin-design-spec.md#67-notifications). Menu bar countdown, without the drip animation: [§6.8](../261206-idea-and-design/phin-design-spec.md#68-menu-bar-countdown).
- Screens and copy: [§4.6](../261206-idea-and-design/phin-design-spec.md#46-screen-by-screen).
- CLI, exit codes, and JSON: [§7](../261206-idea-and-design/phin-design-spec.md#7-cli-phin), [§7.1](../261206-idea-and-design/phin-design-spec.md#71-exit-codes), [§7.2](../261206-idea-and-design/phin-design-spec.md#72-json).
- Security and privacy: [§11](../261206-idea-and-design/phin-design-spec.md#11-security-and-privacy).
- Performance budget: [§12](../261206-idea-and-design/phin-design-spec.md#12-performance-budget). Formal sign-off is in 1.0, but the beta must not knowingly break the budget.

### Decisions this spec adds

- **Final identifiers before the first public build.** Sparkle updates and the helper's registration depend on the bundle identifiers and the appcast URL. Fix them before the first beta build ships. This brings forward part of the M9 check in [design spec §18](../261206-idea-and-design/phin-design-spec.md#18-verification-still-needed).
- **Helper updates.** The app and helper exchange versions when they connect. After an app update, a helper with a different version first finishes any pending restoration, then the app replaces it through `SMAppService`. M4 verifies whether replacing it needs the user's approval again.
- **Sleep without the helper.** The "Sleep now" end action must work on a Mac that never set up lid-closed mode. M3 finds a way that needs no root. Once the helper is approved, sleep goes through it.
- **Debug fact overrides.** Debug builds have a hidden panel that simulates low battery, heat, a missing reading, or a lost helper on real hardware. Release builds don't include it.
- **Sandbox detection.** If the socket connection fails with a permission error, the CLI treats it as a sandbox and exits 5 with "Phin can't be reached from this sandbox". A missing socket or a refused connection means Phin isn't running.

## Testing Decisions

- **A good test** drives behavior through a public seam. It checks outcomes a user or caller could see: effects, the snapshot, CLI output and exit codes, files on disk. It never reaches into private state, and it reads like the user story it protects.
- **Seams**, highest first. There are three: the engine carries almost everything, the process boundary has contracts the engine can't see (exit codes, silence, latency), and hardware can't be automated.
  1. **The engine interface.** Commands, facts, and effect results go in; effects and the snapshot come out. The tests use fake continuous and wall clocks. Nearly all behavior is tested here:
     - every stop condition and cap, overlapping sessions, grace, and the pause;
     - real sleep;
     - approvals and their deadlines;
     - turn sessions, superseding, and waiting for you;
     - missing readings and a stale effect result;
     - restarts and PID reuse.
  2. **The `phin` binary against a real socket server.** The server runs the real engine with a fake platform. This seam covers:
     - golden tests for CLI output and exit codes;
     - caller recognition from controlled process trees;
     - `phin run` exit propagation;
     - exit 5 inside `sandbox-exec` with a no-network profile;
     - hook silence and latency;
     - replay of recorded hook payloads.
  3. **Real hardware.** The M0 and M4 checklists on a MacBook cover the helper and the platform adapters: lid, lock, power, restoration, and reboot. They're run by hand, outside CI, and the evidence is recorded.
- **The installer** is tested against settings-file fixtures:
  - an empty file;
  - a file with another tool's hooks, shaped like Orca's;
  - a malformed file;
  - a file with Phin already installed;
  - a file with an older Phin entry.

  The tests check the merge, the backup, running the installer twice, and that uninstall removes only Phin's entries.
- **Recorded payloads.** M5 captures real Claude Code hook payloads for each supported Claude Code version, keeping only the allowed fields. The supported version range comes from them.
- **The app UI** is checked by walking the [§4.7 acceptance scenarios](../261206-idea-and-design/phin-design-spec.md#47-experience-acceptance) that apply to the beta. The walkthrough is in English and uses the keyboard, VoiceOver, light and dark appearance, and Reduce Transparency. The beta has no screenshot tests.
- **CI** runs the Rust tests and the Xcode build on every PR, on a macOS runner. Hardware results go in the PR that closes the slice.
- **Prior art:** none yet, because the repository holds only docs. These tests set the patterns. The harness feature will reuse the payload-replay seam as its conformance suite.

## Out of Scope

- **Next feature (design spec M7):** the agent harness, Codex hooks, and other agents.
- **1.0, design spec M6:** Vietnamese, the designed Settings window, the drip animation, the menu bar switches, and the support links.
- **1.0, design spec M8 and M9:** performance sign-off, the Homebrew cask, and the stable channel.
- **1.1:** widgets, Control Center, App Intents and Shortcuts, battery temperature in the menu bar, the MCP server, and the agent skill.
- **Cut from 1.0:** automatic agent detection and quiet detection.
- **v2 and v3:** scheduled agent runs, keeping the Mac awake while an app runs, phone notifications, CPU temperature, Linux, and Windows.
- **Never in this feature:** Intel Macs, lid-closed mode on macOS versions other than 27, sandbox exceptions, and the Mac App Store.

## Further Notes

- **Steps that need a person.** Agents can't do these, and the plan marks each one:
  - approving the helper in System Settings;
  - closing and opening the lid, unplugging, and rebooting;
  - creating the Developer ID Application certificate, which shows the account holder's personal name;
  - keeping the notarization credentials and the Sparkle signing key;
  - deciding the GitHub organization and the final identifiers;
  - the go/no-go call after M0.
- **Starting point on 12 Dec 2026:**
  - The test Mac is a 14-inch MacBook Pro (M2 Pro, Mac14,9) running macOS 27.2.1, with Xcode 27.2.
  - Rust and XcodeGen aren't installed yet.
  - The only signing certificate is Apple Development, on a paid Individual team.
  - Orca already runs `caffeinate` and has its own hooks in the Claude Code and Codex settings.
- **Main risks:**

  | Risk | Response |
  |---|---|
  | Lid-closed mode fails on macOS 27 | The M0 go/no-go |
  | The private lock call stops working | The "Immediately" fallback |
  | Claude Code changes its hook events | A version gate and recorded payloads |
  | `prompt_id` is missing before the first user input | The hook starts nothing; the CLI still works |
  | Hooks can't reach the socket | Verified in M5 |
  | A root helper fails notarization or updating | The release pipeline is built as soon as the helper exists |
- **Decisions to confirm.** These go beyond the design review:
  - the beta Settings list;
  - pulling forward persistence, "Remove Phin…", and the app icon;
  - a still drop instead of the drip animation;
  - agent-neutral turn operations in the engine;
  - the three test seams;
  - the five decisions this spec adds, above.

  The spec also relies on the details added to the design spec after its review, such as "Until you stop it" and how long `phin run` lasts.
