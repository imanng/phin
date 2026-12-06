# Phin — design and build plan

*Close the lid. Keep it brewing.*

| | |
|---|---|
| Status | **v1.0.1 · 6 Dec 2026 · final for the v1 build** (the checks in §18 still need doing) |
| Idea | [IDEA.md](IDEA.md): what Phin is and why |
| Design | "Phin demo design" canvas: https://claude.ai/artifact/X3XKj8BAvF15m9zZzbLYeH (private to its owner). §4.5–§4.6 and Appendix A hold everything needed to build without it. |
| Repo | `github.com/phin-app/phin` (org name to claim) |
| License | MIT |
| Platforms | macOS 14+ first (Liquid Glass on macOS 26), then Linux, then Windows |

Phin keeps a computer awake, even with the lid closed, for as long as you or an AI agent needs it. It lets the computer sleep again as soon as the work is done or it stops being safe. It lives in the menu bar, needs no setup to start, and has a small CLI that agents call themselves.

The name comes from the *phin*, the Vietnamese drip coffee filter: slow drip, all-night awake.

**If this spec and the canvas disagree, this spec wins.** Known differences are listed in §4.4.

---

## 1. Principle #1: lightweight, for every user

Every feature, PR and dependency is checked against these rules. If a change breaks one, it does not ship.

1. **The menu stays small.** One main action plus the quick settings in the design (eight today). New options go to All settings, not the menu. No trigger rule engine: presets come from the first-launch question instead.
2. **Works on first run.** Safe defaults, nothing to configure. Admin approval is asked only when the user first turns on lid-closed mode.
3. **Resource budget.** App bundle under 10 MB. Idle: under ~30 MB RAM and ~0% CPU. Event-driven: react to power, thermal, lid, display and process-exit events. The only timers are one for the next session deadline; during a session, the menu bar countdown (once a minute), battery temperature (every 60 s) and the quiet check (every 30 s, when used); and the agent watch (every 15 s, only when turned on). The only animation is the menu bar drip (§6.8), and it pauses whenever nobody can see the menu bar.
4. **Opt-in** for anything that needs extra permission or touches other apps: scheduled agent runs, the MCP server, adding hooks or skills to agent tools, the agent watch.
5. **Not doing:** gaming tools, keyboard cleaning lock, virtual displays, mouse jiggling, fan control.

## 2. Who it is for

- **Everyday user.** Wants the download, render, export or video to keep going with the lid closed. Never opens Settings. Reads plain words, not "assertions" or "sessions".
- **AI agent user.** Runs Claude Code, Codex, Cursor and similar. Wants the Mac awake exactly while agents work, safely, even in a bag.
- **Developer / automation.** Wants a CLI, JSON, MCP and hooks. These sit in Settings > Automation.

## 3. Competitive context (Dec 2026)

Many keep-awake tools exist: Amphetamine (closed source, App Store), Keepresso, Adrafinil (agent-focused, macOS 26.4+), Double Shot and NoNap.

The one to measure Phin against is **Keepresso**: a native Swift app under GPL-3.0 for macOS 14+. Its GitHub page in October 2026 listed:
- lid-closed mode and battery, heat and time stops;
- a large trigger engine;
- for agents: leases with heartbeats, a CLI, an MCP server and an agent skill; detection of Claude Code, Cursor, Codex, Grok and Antigravity; scheduled AI runs;
- a menu bar countdown and 15 languages without Vietnamese;
- extras such as gaming tools and a virtual display.

Where Phin stands:

- **Simplest** of the agent-aware tools (rule 1): no rule engine, no extra tools.
- **The user is in charge of agents:** a reason for every request, approval the first time, per-agent limits, never past the user's limits.
- **No heartbeats for local agents:** sessions are bound to the agent process (§6.5).
- **Safer defaults with the lid closed:** separate, stricter limits; Low Power Mode before stopping; 60 s warning.
- **Vietnamese and English** at launch.
- **Cross-platform core** in Rust, with native UI per platform.
- **MIT.** Learn ideas from GPL projects; never copy their code.

## 4. Product surface

All screens are on the design canvas. Copy is plain language, English first, Vietnamese second.

### 4.1 Screens

| Surface | What it does |
|---|---|
| Menu bar icon | Template glyph drawn from the app icon (Appendix A). Off: empty glass, nothing else. During a session the glass fills drop by drop and a pill beside it counts down, e.g. `[glass] 00:59` (§6.8). |
| Menu — off | Main action **Keep awake for …** with time chips (30 min, **1 hr**, 2 hr, No limit) and "When it's done" (Sleep as usual, Lock the screen, Sleep right away). Quick settings: Lid closed, AI agents, Lock on close, Charger only, "Let it sleep at battery" (10–50%), "Stop when my Mac gets" (Warm, Hot, Very hot). Footer: battery %, heat word, link to All settings. |
| Menu — awake | Who keeps the Mac awake (You; Claude Code with its reason and "Working now"), +30 min, stop each one, battery / heat / lid status, four quick toggles, **Let my Mac sleep now**. When nothing is left: "Nothing needs your Mac right now. It will go to sleep in 3 minutes." |
| Agent asks | First request from an agent: reason, how long, lid closed yes/no. **Allow this time** / **Always allow** / **Don't allow**. Shown as a panel under the menu bar icon, plus a notification with the same actions. |
| First launch | "What will you use Phin for?" (pick one or more; sets presets, §4.3), then three skippable steps: open at login, allow lid-closed mode, connect AI agents. |
| All settings | Tabs: Safety, AI agents, Automation, General, About (§4.2). About has version, updates, "Support Phin" (Sponsor on GitHub, Buy me a coffee) and links (source, report a problem, what's new, MIT License). |
| Control Center & widgets | macOS 26 Control Center control; small and medium desktop widgets. |
| App icon | A phin on a glass of cà phê sữa: five flat shapes, three colors, in Default, Dark, Clear and Tinted looks (Appendix A). Build it in Icon Composer from flat layers; macOS 26 adds the glass shine. |

### 4.2 Settings: what each control does

| Control | Where | Default | Meaning |
|---|---|---|---|
| Lid closed | menu, Safety | on | Sessions you start keep running with the lid closed. Needs the helper; first use asks for admin. |
| AI agents | menu | on | Agents may ask Phin to keep the Mac awake. Off: agent requests get exit 3. Subtitle shows how many agents are connected. |
| Lock on close / Turn off the screen and lock | menu, Safety | on | When the lid closes during a session: display off and lock. |
| Charger only / Only stay awake when plugged in | menu, Safety | off | Lid-closed mode works only on power (§6.4). |
| Let it sleep at battery / Let my Mac sleep at | menu, Safety | 20% | Battery floor, lid open. |
| Lid closed on battery, sleep at | Safety | 30% | Battery floor, lid closed. |
| Stop when my Mac gets / Lid open: stop when my Mac is | menu, Safety | Hot | Heat limit, lid open. |
| Lid closed: stop when my Mac is | Safety | Warm | Heat limit, lid closed. |
| Stop if the battery is over | Safety | 45 °C | 40 / 45 / 50 °C. |
| Stay awake for at most | Safety | 12 hours | 4 / 8 / 12 / 24 hours, or No limit (applies only while on power). |
| Lid closed on battery, at most | Safety | 4 hours | 1 / 2 / 4 hours. |
| Use Low Power Mode on battery | Safety | on | With the lid closed on battery, turn Low Power Mode on; restore it after. |
| Per-agent permission | AI agents | Ask me first | Always allow / Ask me first / Never, plus a time limit (default 8 hours). |
| Notice agents automatically | AI agents | off | The agent watch (§6.5). Turned on by the AI agents preset. |
| Let agents use lid-closed mode | AI agents | on | Agents still follow the user's battery, heat and time limits. |
| Scheduled agent runs | Automation | off | Beta, v2 (§6.6). |
| Command-line tool | Automation | — | Shows where `phin` is installed; install button for DMG installs (§9). |
| MCP server | Automation | off | §8.3. |
| Phin skill for agents | Automation | — | Buttons: Add to Claude Code, Add to Codex (§8.4). |
| Open Phin when I log in | General | on | `SMAppService.mainApp`. |
| Language | General | macOS language | English or Tiếng Việt; English if neither. |
| When a session ends | General | Sleep as usual | Default for the menu's "When it's done". |
| Show time left in the menu bar | General | on | The countdown pill (§6.8). Off: only the glass fills. |
| Drip animation | General | on | A drop falls every 3 s in the menu bar while brewing (§6.8). Off: the drop stays still. |
| Show temperature in the menu bar | General | off | Battery temperature next to the icon (§4.4). |
| Keep the screen on | General | off | During your sessions the display stays on too. |
| End "No limit" when my Mac goes quiet | General | off | §6.2. |
| Install updates automatically | About | on | Sparkle. |

Heat words map to `ProcessInfo.thermalState`: **Warm = `fair`, Hot = `serious`, Very hot = `critical`**. The menu shows "Cool" for `nominal`.

### 4.3 First-launch presets

| Choice | Hint shown | Sets |
|---|---|---|
| AI agents | connect your agents | AI agents on, Notice agents automatically on; step 3 offers hooks and the skill |
| Downloads & renders | stay awake until big jobs finish | End "No limit" when my Mac goes quiet on; menu time defaults to No limit |
| Presentations & video | keep the screen on | Keep the screen on |
| Mac as a server | stay awake only when plugged in | Charger only on; Stay awake for at most: No limit; Open at login on |

Presets only change settings. Everything stays editable later.

### 4.4 Where this spec differs from the canvas

- The menu's heat default is **Hot**, not Warm. Warm applies by itself when the lid is closed.
- **MCP server** is off by default (rule 4); the canvas shows it on.
- **Notice agents automatically** is off unless the AI agents preset is picked; the canvas shows a user who picked it.
- The temperature number in the menu is the **battery temperature** in v1 (public API). CPU °C, shown in the canvas, comes in v2.
- Settings gains **Keep the screen on** and **End "No limit" when my Mac goes quiet** (General), and **No limit** in "Stay awake for at most". The first-launch presets need them.
- The canvas draws the Control Center part as one module with three buttons. macOS 26 controls are single toggles or buttons, so build three controls (§4.6).

### 4.5 Visual language

Build natively in SwiftUI with system components. The canvas imitates them in HTML: it uses Inter as a stand-in for SF Pro and CSS blur as a stand-in for Liquid Glass.

| Token | Value | Use |
|---|---|---|
| Accent | `#6F4E37` coffee brown | primary buttons, switches that are on, slider fill, selected states (the app's `AccentColor`) |
| Accent text on dark | `#D4B08C` | accent-colored text in dark mode (keeps 4.5:1) |
| Link | `#5A3E2B` (hover `#3F2B1E`) | text links in light mode |
| Text | `#1C1917` / `#44403C` / `#57534E` | primary / secondary / tertiary on light glass. In dark mode use the system label colors. |
| Done | `#166534` on `#DCFCE7` | "Done" badges in First launch |
| Warning | system orange | the countdown pill during a safety warning |
| Font | SF Pro (system), monospaced digits for times and percentages | title 17 pt semibold · hero 20 pt bold · body 14–15 pt · secondary 13 pt · pill and caption 12 pt |
| Radius | panel 28 · cards and tiles 20 · controls fully rounded (pill) | |
| Spacing | 16 pt panel padding, 12 pt between groups | |
| Targets | ≥ 44 pt for anything clickable | |

- **Glass.** On macOS 26 the menu panel, Agent asks panel and widgets use Liquid Glass (`glassEffect`). On macOS 14–15 they use `.ultraThinMaterial`. The canvas values, for reference:
  - panel: white at 74%, 1 pt white border at 75%, blur 30 with saturation 180%, shadow `0 24 60` at 35%;
  - cards: white at 60%, border white at 85%.
- **Icons.** SF Symbols for UI glyphs, and the Phin glyph (Appendix A) for the brand.
- **Motion.** Only the menu bar drip (§6.8). Follow Reduce Motion everywhere.
- **Words.** Plain and short: "Keep awake", "Let my Mac sleep now", "Lid closed". Never "assertion", "session" or "lease" in the UI.

### 4.6 Screen by screen

Exact copy is in quotes. `{…}` marks text that changes.

**Menu — off** (popover, 380 pt wide)
1. Header: app icon (30 pt), "Phin", a status pill "Normal sleep", and a settings button (gear; VoiceOver: "All settings").
2. Main card:
   - "Keep my Mac awake for" with a segmented control: "30 min" · **"1 hr"** · "2 hr" · "No limit".
   - "When it's done": a menu with "Sleep as usual" · "Lock the screen" · "Sleep right away".
   - Primary button that follows the choice: "Keep awake for 30 min" / "Keep awake for 1 hour" / "Keep awake for 2 hours" / "Keep awake until I stop".
3. Quick toggles, a 2 × 2 grid of switch tiles at least 68 pt tall, each with a subtitle for on / off:
   - "Lid closed": "Keeps running" / "Mac sleeps"
   - "AI agents": "{n} connected" / "Off"
   - "Lock on close": "Screen locks" / "Off"
   - "Charger only": "Needs charger" / "Battery OK"
4. "Let it sleep at battery": a slider from 10% to 50% in steps of 5, showing its value ("20%").
5. "Stop when my Mac gets": a segmented control, "Warm" · **"Hot"** · "Very hot".
6. Footer: battery "{82%}", heat "{Cool} · {31°C}" (battery temperature in v1) and a link "All settings".

**Menu — awake**
1. The menu bar item is highlighted and shows the countdown, e.g. "01:12" (§6.8).
2. Header: "Phin" with the status pill "Awake".
3. Hero: "Your Mac is awake" and "You can close the lid. Everything keeps running." (when lid-closed mode is on).
4. One row per session, each with a stop button (✕; VoiceOver: "Stop {name}"):
   - "You": "{1 hr 12 min left}", with a "+30 min" button.
   - An agent: "Claude Code", "{Running tests · project-x}", "Working now".
5. When every session has ended: "Nothing needs your Mac right now. It will go to sleep in 3 minutes." with a "Keep it awake" button.
6. Three status chips:
   - "{64%}" / "Stops at {20%}"
   - "{Cool}" / "{31°C}"
   - "Lid open" / "OK to close", or "Lid closed"
7. Quick toggles as four round buttons: "Lid closed", "AI agents", "Lock", "Charger only".
8. "Let my Mac sleep now" ends every session and skips the grace period.
9. Footer: "Phin stops on its own if the battery runs low or your Mac gets too warm."

**Agent asks** (panel under the menu bar icon, plus a notification with the same buttons)
- "{Codex} wants to keep your Mac awake"
- "First time asking. Phin will remember your answer."
- "Reason": the agent's reason in quotes, e.g. "“Run the full test suite and fix any failures.”"
- "For up to" "{2 hours}" · "With the lid closed" "{Yes}"
- "Phin still lets your Mac sleep at {20%} battery or if it gets too warm."
- Buttons:
  - **"Allow this time"** (primary): this session only.
  - "Always allow {Codex}": sets the agent to Always allow.
  - "Don't allow": the agent gets exit 3.
  - With no answer, the request stays pending (§7).

**First launch** (window, about 640 pt wide)
- App icon (70 pt), "Welcome to Phin", "Close the lid. Keep it brewing."
- "What will you use Phin for?", with chips you can pick several of: "AI agents" · "Downloads & renders" · "Presentations & video" · "Mac as a server".
  - Hint with nothing picked: "Pick one or more. You can change this later."
  - Hint with some picked: "Phin will {connect your agents, stay awake until big jobs finish, …}. You can change this later." Presets: §4.3.
- Three numbered steps, each with a button that turns into a green "Done" badge:
  1. "Start Phin when you log in": "So it's ready whenever you need it." Button: "Turn on".
  2. "Allow lid-closed mode": "macOS asks for your password once. Phin only uses it to turn sleep on and off." Button: "Allow".
  3. "Connect your AI agents": "We found {Claude Code and Codex} on this Mac." Button: "Connect".
- Footer: "Skip anything now and change it later in the menu." Buttons: "Skip" · **"Get started"**.

**All settings** (window, about 840 × 840 pt; tabs "Safety" · "AI agents" · "Automation" · "General" · "About"). Controls and defaults are in §4.2.
- **Safety:**
  - "Battery": "Let my Mac sleep at" · "Lid closed on battery, sleep at".
  - "Time": "Stay awake for at most" · "Lid closed on battery, at most".
  - "Heat": "Lid closed: stop when my Mac is" · "Lid open: stop when my Mac is" · "Stop if the battery is over".
  - "When the lid closes": "Turn off the screen and lock" · "Use Low Power Mode on battery" · "Only stay awake when plugged in".
- **AI agents:**
  - One row per agent with its status line, e.g. "Can keep your Mac awake for up to 8 hours", "Asks you first, every time", or "Not set up yet" with a "Connect" button. Each row has a menu: "Always allow" · "Ask me first" · "Never".
  - "Rules for agents":
    - "Notice agents automatically": "Keep your Mac awake while a known agent is working."
    - "Let agents use lid-closed mode": "They still follow your battery, heat and time limits."
- **Automation:**
  - "Scheduled agent runs" with a "Beta" badge (v2).
  - "For developers":
    - "Command-line tool": "phin · installed in {/usr/local/bin}".
    - "MCP server": "Lets agents ask Phin directly, without the terminal."
    - "Phin skill for agents": "Teaches agents when to keep your Mac awake, and to give a reason." Buttons: "Add to Claude Code" · "Add to Codex".
- **General:** "Open Phin when I log in" · "Language" ("English" · "Tiếng Việt") · "When a session ends" · "Show time left in the menu bar" · "Drip animation" · "Show temperature in the menu bar" · "Keep the screen on" · "End “No limit” when my Mac goes quiet".
- **About:**
  - App icon (80 pt), "Phin", "Version {1.0.0 (100)}", "Close the lid. Keep it brewing."
  - "Updates": "Check for updates" (then "Phin {1.1.0} is ready" with "Install and restart") and "Install updates automatically".
  - "Support Phin": "Phin is free and open source. If it saved your night, buy the developer a cà phê." Buttons: "Sponsor on GitHub" · "Buy me a coffee".
  - Links: "Source code" · "Report a problem" · "What's new" · "MIT License".
  - "Remove Phin" (§6.4).

**Control Center and widgets** (macOS 26 controls; widgets on macOS 14+)
- Controls:
  - "Phin" (toggle), with the subtitle "Awake · {1 hr 12 min left}" or "Tap to keep awake".
  - "Phin +30 min" (button).
  - "Phin lid closed" (toggle).
- Small widget (systemSmall): status, time left and one button, "Keep awake" or "Stop".
- Medium widget (systemMedium): status, the agent line "{Claude Code · Running tests}", "+30 min" and "Stop".

**App icon and menu bar glyph:** Appendix A. Menu bar states and motion: §6.8.

## 5. Concepts

- **Session.** One reason to stay awake: owner, optional reason, optional end time, stop conditions and end action. The Mac stays awake while at least one session is active.
- **Owner.** `user` (menu, widget, Control Center, Shortcuts, terminal) or `agent` (name and process).
- **Binding.** What ends a session when its owner goes away. Agent sessions are bound to the agent's process (§6.5) and end when it exits. A session with nothing to bind to, such as a caller from another machine or a detached process, is a **lease**: it lasts 5 minutes unless refreshed with a heartbeat.
- **Policy.** The user's safety limits plus per-agent permission and limits. Agents can never go past them.
- **End action.** What happens when the last session ends: `sleep_as_usual` (default), `lock_screen` or `sleep_now`.
- **Grace period.** After the last session ends, wait 3 minutes before allowing sleep, because agents pause between steps. Skipped for `sleep_now`, safety stops and "Let my Mac sleep now".

## 6. Behavior

### 6.1 Session lifecycle

```
            ask me first                       safety warning (60 s)
 request ──► pending ──approve──► active ─────────────────────► stopping ──► ended
    │           └──deny──► rejected  │  ▲                           │
    └── always allow ───────────────►│  └───── condition cleared ───┘
                                     └──► ended (time up, stopped, owner exited,
                                                 lease expired, agent idle, quiet)
```

- `pending` exists only for agents set to "Ask me first". If the user approves later while the agent is still running, the session starts by itself.
- `stopping` begins 60 s before a safety stop (battery floor, heat, battery temperature, max time). The menu, a notification and `phin status` say why. If the condition clears, the session returns to `active`.
- A session the user stopped is not restarted by a refresh of the same id: the agent gets exit 3 ("stopped by you"). A new prompt, which fires a new hook event, may start a new session.
- Every change is written to History with a reason code.

### 6.2 Stop conditions

| Condition | Applies to | Default |
|---|---|---|
| Time up | sessions with an end time | menu chips, `--for`, `--until` |
| Stopped | any | menu ✕, "Let my Mac sleep now", `phin off` |
| Owner exited | bound sessions | immediately (process-exit event) |
| Lease expired | unbound sessions | no heartbeat for 5 minutes |
| Agent idle | sessions from the agent watch | no activity for 20 minutes |
| Mac went quiet | your No limit sessions, if turned on | quiet for 10 minutes |
| Safety limits | all | §6.3 |

"Quiet" means all three hold: no other app is holding a keep-awake assertion, CPU use is under 10%, and network traffic is under 50 KB/s. Checked every 30 s, only during sessions that use it.

### 6.3 Safety limits (user-editable; agents cannot exceed them)

| Rule | Lid open | Lid closed |
|---|---|---|
| Battery floor (on battery) | 20% | 30% |
| Heat (thermal state) | Hot (`serious`) | Warm (`fair`) |
| Battery temperature | over 45 °C | over 45 °C |
| Max time | 12 hours | 4 hours on battery, 12 hours on power |
| Low Power Mode | unchanged | on while on battery, restored after |

- Heat and battery-temperature limits count only after **3 minutes** over the limit.
- **Cool down first, stop second.** When a heat limit is reached and Low Power Mode is off, Phin turns it on and checks again 3 minutes later. It stops only if the Mac is still over the limit. This needs the helper; without it, Phin stops right away.
- The battery warning starts when the battery reaches the floor; the stop follows 60 s later.
- Lid-closed-on-battery time counts from when the lid closed on battery. "+30 min" never pushes a session past its max time.
- The battery floor is not optional: with `disablesleep` on, macOS no longer sleeps by itself when the battery runs low.

### 6.4 Lid-closed mode (macOS)

- **On:** the root helper runs `/usr/bin/pmset -a disablesleep 1` while at least one active session allows lid-closed mode. **Off:** `... 0` as soon as none does.
- When the lid closes with **no external display**:
  - turn the built-in display off (`pmset displaysleepnow`); without this the panel can stay lit under the lid;
  - lock the screen if Lock on close is on (Q1).
- With an external display connected, lid rules don't apply: macOS clamshell mode already handles it.
- **Charger only:** on battery, lid-closed mode is off. If the lid is already closed when power is lost, Phin turns sleep back on and calls the helper's `sleepNow`.
- **Crash safety:**
  - The helper restores `disablesleep` and Low Power Mode to the values it found if the app's connection drops and doesn't come back within 10 s.
  - `SleepDisabled` survives reboots, so at boot (`RunAtLoad`) the helper checks its marker and restores both.
  - "Remove Phin" in About restores everything and unregisters the helper.

### 6.5 Agents

- **How Phin learns an agent is working**, best first:
  1. Hooks: Claude Code; Codex and Cursor where available (Q3, Q8).
  2. The agent calls `phin` or the MCP server itself; the skill tells it how.
  3. Agent watch (opt-in). Phin looks for known agent processes every 15 s: `claude`, `codex`, `cursor-agent`, `gemini`, `opencode`, `aider`, `amp`, `copilot`. "Working" means its CPU time is growing or it has a child process running. After 20 minutes without either, the session ends. An agent waiting at a prompt counts as idle.
- **Who is calling.** The app reads the caller's pid from the socket (`LOCAL_PEERPID`) and walks up its parent processes (up to 16 levels). If it finds a known agent process, it treats the call as an agent call bound to that process. `PHIN_AGENT=<name>`, sent by the CLI from its environment, can also mark a call as an agent call. Nothing can turn an agent call into a user call.
- **Policy per agent:** Always allow / Ask me first (default for new agents) / Never. Each agent has a time limit (default 8 hours) and a "may use lid-closed mode" switch (default on, inside the user's limits).
- **Reason:** required for every agent request, never for the user. Hook sessions get one automatically, for example `Claude Code: working in project-x` from `cwd`.
- Agents can stop only their own sessions.
- Agent rules protect against over-eager but well-behaved agents. **They are not a security boundary:** anything running as the user can quit Phin.

### 6.6 Scheduled agent runs (v2, Beta, opt-in)

Read the schedules of local agent tools (Claude Desktop routines, Codex automations), but only their names and times, never prompts. Wake the Mac a few minutes early (helper: `pmset schedule wake`), keep it awake until the run ends, then apply the end action. Verify each tool's schedule storage before building (Q4).

### 6.7 Notifications

Kept to a minimum, each one optional:

- a safety stop is coming in 60 s (with the reason);
- a session was ended by a safety rule;
- an agent asks for permission (with Allow this time / Always allow / Don't allow actions);
- an update is available (Sparkle, About tab).

### 6.8 Menu bar countdown

The menu bar item answers "how long until my Mac can sleep?" at a glance: the glass brews, the pill counts down.

| State | Glass | Drop | Pill |
|---|---|---|---|
| Off | empty | none | none |
| Your timed session running | fills in 5 steps: empty for the first 20% of the session, then 1/5, 2/5, 3/5, 4/5 | falls while the glass is empty to 3/5; gone at 4/5 | time left, `HH:MM` |
| Last session ended (grace period) | full | none | `00:03` → `00:01`, then off |
| No timed session of yours, but No limit or an agent keeps the Mac awake | 3/5, steady | falls | `∞` |
| Safety stop coming (60 s warning) | as before | as before | turns amber |

The drop is what tells "brewing" from "off" when the pill is hidden: an empty glass with a drop has just started; an empty glass without one is off.

- The countdown follows your own timed session that ends last. If an agent is still working when it ends, the item switches to `∞`.
- The pill shows hours and minutes, rounded up (never `00:00` while running), and changes once a minute. No seconds.
- **Drip animation.** Every 3 s a drop forms under the phin (about 0.9 s), hangs for a moment, falls to the coffee (about 0.7 s) and disappears into it. The rest of the cycle is still. Draw it as a short frame sequence at about 12 fps and stay idle between drips.
- The drip pauses, with the drop resting under the phin, when the display is asleep or the lid is closed, the screen is locked, Reduce Motion or Low Power Mode is on, or Drip animation is off.
- "+30 min" recalculates the level, so the glass can drop back a step.
- Pill: monospaced digits, 12 pt semibold, a light system fill behind it. Highlighted with the rest of the item when the menu is open.
- VoiceOver reads the item as "Phin, 1 hour 12 minutes left".

## 7. CLI (`phin`)

One Rust binary. It is also the hook handler and the MCP server.

```
phin on      [--for 2h | --until 07:00] [--reason TEXT] [--lid | --no-lid]
             [--id NAME] [--pid PID] [--wait SECONDS] [--json]
phin off     [ID | --all] [--json]
phin run     [--for 2h] [--reason TEXT] [--lid | --no-lid] -- CMD [ARGS...]
phin heartbeat ID
phin status  [--json] [--watch]
phin hook    claude-code | codex | cursor     # reads hook JSON on stdin, prints nothing
phin hooks   install | uninstall  claude-code | codex | cursor
phin mcp                                      # MCP server over stdio, when turned on
phin doctor                                   # checks app, helper, socket, hooks, settings
phin version
```

- **Durations:** `90s`, `30m`, `2h`, `1h30m`. `--until HH:MM` means the next time it is that local time.
- **User calls** have no end time unless given; max time still applies.
- **Agent calls** are bound to the agent process (§6.5) and limited by the agent's time limit; `--for` can end them sooner. `--pid` binds to another process the caller owns. Repeating `on` with the same `--id` refreshes the session.
- **Missing reason:** an agent call without `--reason` exits 2 with `phin: agents must say why, e.g. --reason "run the test suite"`.
- **Approval:** for an agent set to "Ask me first", `on` waits up to `--wait` seconds (default 30) for the user. Still pending → exit 4; the session starts by itself if approved later.
- **`phin run`** always runs the command and returns its exit code. If Phin is unavailable or says no, it prints one warning to stderr and runs the command anyway.
- **`phin off`** from an agent stops only that agent's sessions, even with `--all`.
- **If the app isn't running,** the CLI starts it in the background (`open -g`) and waits up to 5 s for the socket.

### 7.1 Exit codes

| Code | Meaning |
|---|---|
| 0 | OK |
| 1 | Error |
| 2 | Usage error (bad flag, missing reason) |
| 3 | Denied (agent set to Never, user said no, AI agents off, or stopped by you) |
| 4 | Pending: still waiting for the user to approve |
| 5 | Unavailable (Phin not installed, or lid-closed mode not approved yet) |

### 7.2 JSON

`phin on --for 6h --reason "run test suite" --json` from an agent, lid closed on battery:

```json
{ "session_id": "claude-7f3a", "state": "active",
  "owner": { "kind": "agent", "name": "Claude Code", "pid": 4242 },
  "reason": "run test suite", "bound_to": "process",
  "ends_at": "2026-12-06T13:00:00+07:00", "lid_closed": true,
  "capped": { "reason": "max_time", "detail": "lid closed on battery: at most 4 hours" } }
```

`capped` is `null` when the request was granted as asked. `bound_to` is `process` or `lease`.

`phin status --json`:

```json
{ "awake": true, "lid": "closed", "external_display": false,
  "power": { "source": "battery", "percent": 64, "battery_temp_c": 31.4, "low_power_mode": true },
  "thermal": "nominal",
  "sessions": [
    { "session_id": "user-1", "owner": { "kind": "user" }, "ends_at": "2026-12-06T08:24:00+07:00" },
    { "session_id": "claude-7f3a", "owner": { "kind": "agent", "name": "Claude Code" },
      "reason": "run test suite", "state": "active" } ],
  "stopping": { "in_s": 60, "reason": "battery_floor", "detail": "battery at 30%, your limit with the lid closed" },
  "last_stop": { "at": "2026-12-06T02:10:00+07:00", "reason": "heat", "detail": "warm for 3 minutes with the lid closed" } }
```

`stopping` and `last_stop` are `null` when there is nothing to report. Reason codes: `timer`, `user_stop`, `owner_exited`, `lease_expired`, `agent_idle`, `quiet`, `battery_floor`, `heat`, `battery_temp`, `max_time`, `power_lost`, `agent_limit`, `policy`.

## 8. Integrations

### 8.1 Claude Code hooks

`phin hooks install claude-code` merges this into `~/.claude/settings.json`. It makes a backup first, can run twice safely, and writes the absolute path of the `phin` link (never the path inside the app bundle, which changes with updates):

```json
{ "hooks": {
  "UserPromptSubmit": [{ "hooks": [{ "type": "command", "command": "/opt/homebrew/bin/phin hook claude-code" }] }],
  "Stop":             [{ "hooks": [{ "type": "command", "command": "/opt/homebrew/bin/phin hook claude-code" }] }],
  "SessionEnd":       [{ "hooks": [{ "type": "command", "command": "/opt/homebrew/bin/phin hook claude-code" }] }]
} }
```

- `UserPromptSubmit` starts or refreshes session `claude-<session_id>`, with the reason taken from `cwd`.
- `Stop` and `SessionEnd` end it; the grace period applies.
- The session is bound to the Claude Code process (found through the hook's parent processes), so no heartbeat is needed. A crash ends it through the process-exit rule.
- A turn waiting on a permission prompt keeps the Mac awake until a limit is reached. v2: use the `Notification` hook to show "waiting for you" and start the idle timer.
- Rules for `phin hook`:
  - print nothing to stdout (Claude Code adds `UserPromptSubmit` stdout to the context);
  - always exit 0;
  - finish well under a second;
  - never block the agent.
- **Sandbox:** Claude Code's sandbox blocks Unix sockets unless they are listed in `sandbox.network.allowUnixSockets`. Hooks should run outside the sandbox (verify, Q3). For agents that call `phin` from sandboxed commands, `hooks install` offers to add Phin's socket path to that list. It adds only that one path, never `allowAllUnixSockets`.

### 8.2 Codex, Cursor and others

Use each tool's hook or notify mechanism where one exists (verify current config, Q3 and Q8). Codex's sandbox may block the socket the same way. Fallback: `phin run -- codex ...` or the agent watch.

### 8.3 MCP server (`phin mcp`, off by default)

| Tool | Input | Result |
|---|---|---|
| `phin_keep_awake` | `reason` (required), `minutes?`, `lid_closed?` | session JSON |
| `phin_heartbeat` | `session_id` | ok |
| `phin_release` | `session_id` | ok |
| `phin_status` | — | status JSON |

Turned on in Settings > Automation, which also has buttons to add it to Claude Code and Codex. Sessions are bound to the agent process that started `phin mcp`. When turned off, `phin mcp` answers every call with a "turned off in Phin settings" error.

### 8.4 Agent skill

Ship `integrations/skill/SKILL.md`. Settings > Automation has buttons to add it to Claude Code and Codex. The skill tells agents to:

- run `phin on --for <estimate> --reason "<what>"` before work likely to take more than ~5 minutes, and `phin off` when done;
- send `phin heartbeat` only if `phin on` reported `"bound_to": "lease"`;
- check `phin status --json` during long work, and if `stopping` is set, save work and tell the user.

### 8.5 macOS system surfaces

- **App Intents:** Keep awake (with a duration), Stop, Toggle. Used by Shortcuts, Spotlight and Siri.
- **Widgets:** small (status and toggle) and medium (status, agent line, "+30 min", Stop). Interactive, through App Intents.
- **Control Center control** (macOS 26): a toggle with a status subtitle.

## 9. Architecture

```
                ┌──────────── Phin.app (Swift, SwiftUI) ─────────────┐
 menu / widgets │  UI ── phin-core (Rust, via UniFFI) ── socket server │◄── phin CLI / hook / MCP
 Control Center │          │ Platform trait                           │      (Rust, JSON-RPC over UDS)
 App Intents    │   macOS adapter (IOKit, ProcessInfo, CG) ── XPC ────┼──► PhinHelper (root, SMAppService)
                └────────────────────────────────────────────────────┘        pmset: disablesleep, lowpowermode,
                                                                               schedule wake, sleepnow
```

- **`phin-core` (Rust, no UI, no OS calls):**
  - session state machine, bindings and leases, policy, safety evaluation, grace and warning timers (one timer for the next deadline);
  - settings and History store;
  - JSON-RPC 2.0 server, one JSON message per line, on a Unix domain socket;
  - all OS access goes through a `Platform` trait, so tests use a fake platform and a fake clock.
- **macOS host (Swift):** embeds the core through UniFFI and implements `Platform` in Swift. Owns the UI, App Intents, widgets, the Control Center control and Sparkle.
- **PhinHelper (Swift, root LaunchDaemon via `SMAppService.daemon`):**
  - XPC methods: `setSleepDisabled(Bool)`, `setLowPowerMode(Bool)`, `scheduleWake(Date)`, `sleepNow()`, `version()`;
  - accepts only connections whose code signature matches Phin.app (`NSXPCConnection.setCodeSigningRequirement`);
  - no other logic; restores state on disconnect and at boot (§6.4).
- **`phin` CLI (Rust):** a thin socket client; hook and MCP modes are subcommands. No async runtime: plain blocking socket I/O.
- **Bundle layout:**
  - CLI at `Phin.app/Contents/Helpers/phin`. Not `Contents/MacOS`: on a case-insensitive disk, `phin` would clash with the app's own `Phin` executable.
  - Helper binary in `Contents/MacOS/PhinHelper`, its plist in `Contents/Library/LaunchDaemons/`.
  - Widgets in `Contents/PlugIns/PhinWidgets.appex`.
- **CLI install:** the Homebrew cask links `phin` (`binary` stanza). For DMG installs, Settings > Automation > Install asks for admin once and links `/usr/local/bin/phin`, creating the folder if needed.
- **Socket and files:**
  - macOS: `~/Library/Application Support/Phin/` holds `phin.sock`, `settings.json`, `sessions.json` and `history.jsonl` (capped at 7 days or 1 MB). If the socket path is longer than 103 bytes (the `sun_path` limit), use `$TMPDIR/phin.sock`.
  - Linux: `$XDG_RUNTIME_DIR/phin.sock`, `$XDG_CONFIG_HOME/phin/`.
  - Windows: named pipe `\\.\pipe\phin`, `%APPDATA%\Phin\`.
- **JSON-RPC methods:** `session.start`, `session.stop`, `session.heartbeat`, `session.list`, `status.get`, `status.subscribe` (event stream), `approval.respond`, `settings.get`, `settings.set`, `history.list`.
- **Restarts:**
  - after the app restarts, resume saved sessions whose owner is still alive and whose time isn't up;
  - after a reboot, all sessions end.

## 10. Platform notes

### macOS

| Need | API | Root? | Event or poll |
|---|---|---|---|
| Keep awake (idle) | `IOPMAssertionCreateWithName`: `PreventUserIdleSystemSleep`, plus `PreventUserIdleDisplaySleep` for "Keep the screen on". Name = `Phin: <reason>`, visible in `pmset -g assertions` | no | — |
| Lid-closed awake | `pmset -a disablesleep 1/0` | yes (helper) | — |
| Lid state | IOPMrootDomain interest notification (`kIOPMMessageClamshellStateChange`); first value from `AppleClamshellState` | no | event |
| External display | `CGGetActiveDisplayList` + `CGDisplayIsBuiltin`; `CGDisplayRegisterReconfigurationCallback` | no | event |
| Display off | `pmset displaysleepnow` | no | — |
| Battery % and power source | `IOPSCopyPowerSourcesInfo` + `IOPSNotificationCreateRunLoopSource` | no | event |
| Battery temperature | IORegistry `AppleSmartBattery` → `Temperature` (units: Q2) | no | 60 s, only during a session |
| Thermal state | `ProcessInfo.thermalState` + `thermalStateDidChangeNotification` | no | event |
| Low Power Mode | read: `ProcessInfo.isLowPowerModeEnabled` (+ power-state notification); set: `pmset -b lowpowermode 1/0` | set: yes | event |
| Owner process exit | `DispatchSource.makeProcessSource(.exit)` (kqueue) | no | event |
| Caller identity | `getpeereid`, `LOCAL_PEERPID` on the socket; `proc_pidpath`, `sysctl KERN_PROCARGS2` for the parent chain | no | per call |
| Agent watch (opt-in) | `proc_listallpids`, `proc_pidpath`, `proc_pidinfo` CPU time | no | 15 s, only when on |
| Quiet check | other apps' assertions: `IOPMCopyAssertionsByProcess` (change notification key: Q9); CPU: `host_statistics(HOST_CPU_LOAD_INFO)`; network: `getifaddrs` byte counters | no | 30 s, only during sessions that use it |
| CPU °C (display only, v2) | private IOHID sensors; hidden if unavailable | no | 30 s, only while the menu is open |
| Liquid Glass | SwiftUI `glassEffect` on macOS 26; `.ultraThinMaterial` on 14–15 | — | — |

### Linux (v3)

- **Lid and sleep:** logind D-Bus `Inhibit("handle-lid-switch:sleep:idle", "Phin", reason, "block")`. Holding the returned file descriptor keeps the inhibitor. Usually no root for the active local session (polkit defaults; verify per distro).
- **Battery and heat:** UPower D-Bus (events), `/sys/class/power_supply`, `/sys/class/thermal`.
- **UI:** tray icon (StatusNotifierItem) and a small popover.

### Windows (v3)

- **Idle:** `SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED [| ES_DISPLAY_REQUIRED])`.
- **Lid:** set the lid-close action to "Do nothing" for AC and DC (`PowerWriteACValueIndex` / `PowerWriteDCValueIndex` on `GUID_LIDSWITCH_ACTION`, then `PowerSetActiveScheme`), and restore the old values after. Check whether this needs admin on managed machines (Q5).
- **Battery and heat:** `GetSystemPowerStatus`. Temperature data is limited, so rely on the battery and time rules.

## 11. Security and privacy

- The helper is the only privileged code: a handful of fixed `pmset` calls, a code-signature check on every connection, no shell string building.
- The socket is created with mode `0600`, and the app checks that the peer has the same user id.
- Agent rules are a guard for well-behaved agents, not a security boundary (§6.5).
- No telemetry. The only network use is Sparkle's update check, which can be turned off.
- Phin never reads prompts, code or conversations. Hooks read only `session_id`, the event name and `cwd`. Scheduled runs read only names and times.
- `settings.json` has a version number and is validated on load; export and import in About (v2).

## 12. Performance budget

| Metric | Target |
|---|---|
| App bundle | < 10 MB (strip, LTO, no async runtime in the CLI) |
| RAM, idle | < 30 MB |
| CPU, idle | ~0% (no timers when there is no session) |
| CPU, active session | < 0.5% average |
| Menu bar drip | < 0.1% CPU average; no frames while paused |
| `phin on` round trip | < 50 ms with the app running |
| Hook handler | < 200 ms, silent |

## 13. Localization and accessibility

- English and Vietnamese at launch (String Catalog). Every user-facing string is localizable, CLI messages included.
- Click targets ≥ 44 px; VoiceOver labels on icon-only buttons; switches use the switch role; text contrast ≥ 4.5:1 on glass.
- Plain words in the UI: "Keep awake", "Let my Mac sleep now", never "assertion".

## 14. Distribution and updates

- Developer ID signing, notarization (`notarytool`), stapled DMG on GitHub Releases.
- Homebrew cask in `phin-app/homebrew-tap` first; the official cask later.
- Sparkle 2 with an EdDSA-signed appcast on GitHub Releases.
- GitHub Actions: build and test on every PR; sign, notarize and release on tags.
- Not on the Mac App Store: the App Store sandbox doesn't allow the privileged helper.

## 15. Testing

- **Core:** unit tests with a fake clock and a fake platform for every row of §6.2 and §6.3, the grace period, warning → recovery, lease expiry, bindings, policy (always / ask / never), "stopped by you", persistence and restart rules, and the menu bar glass level and pill text at every step boundary (§6.8).
- **CLI:** golden tests for text output, JSON and exit codes; agent detection with a fake process tree; `phin run` passing through exit codes.
- **Integration (macOS CI):** CLI ↔ app socket, helper XPC with a test signing identity.
- **Manual checklist on real hardware (Apple Silicon and Intel):**
  1. lid closed on battery for 30 minutes: still running, display off, locked;
  2. the battery floor triggers and the Mac sleeps;
  3. a simulated heat stop, with Low Power Mode tried first;
  4. kill the app → sleep restored within 10 s;
  5. reboot with `SleepDisabled` set → restored at boot;
  6. external display connected: lid rules skipped;
  7. Charger only: unplug with the lid closed → the Mac sleeps;
  8. quiet check: a download keeps it awake; when it finishes, the session ends about 10 minutes later;
  9. Claude Code hooks: nothing printed in Claude Code; the session ends after the turn.

## 16. Build plan

Each milestone ends with its tests passing and a short demo. Do them in order.

| # | Milestone | Done when |
|---|---|---|
| M0 | Repo scaffold: Cargo workspace (`core`, `cli`, `ffi`), XcodeGen project (`Phin`, `PhinHelper`, `PhinWidgets`), MIT license, CI | `cargo test` and the Xcode build pass in CI |
| M1 | `phin-core`: sessions, bindings, leases, policy, safety evaluation, timers, store, JSON-RPC server | every §6.2 and §6.3 case is covered by tests with fakes |
| M2 | `phin` CLI: commands, durations, exit codes, JSON, `run` | golden tests pass; `on`, `off` and `status` work against a test server |
| M3 | macOS app skeleton: menu popover (off / awake), menu bar glass and countdown (§6.8), UniFFI bridge, idle assertions, caller detection, open at login | the menu keeps the Mac awake with the lid open; `pmset -g assertions` shows `Phin: ...`; the countdown matches the session |
| M4 | PhinHelper: SMAppService daemon, XPC, `disablesleep`, `lowpowermode`, `sleepNow`, restore on disconnect and at boot, code-sign check | lid-closed mode works; `kill -9` the app → `SleepDisabled` back to 0 within 10 s |
| M5 | Lid and safety: clamshell events, display off, lock, external display, Charger only, battery / heat / battery temperature / max time, cool-down, 60 s warnings, notifications, History | manual checklist items 1–7 pass |
| M6 | Agents: `phin hook` and `hooks install` for Claude Code, policy and the Agent asks panel, approval wait, skill file, MCP server, agent watch | a Claude Code turn keeps the Mac awake exactly while it works; a new agent triggers the panel |
| M7 | All settings (five tabs), First launch with presets, Keep the screen on, quiet check, Vietnamese | every control in §4.2 works and persists; checklist item 8 passes |
| M8 | App Intents, widgets, Control Center control (macOS 26), Liquid Glass styling, app icon and menu bar glyph (Appendix A) | widget and Control Center toggle start and stop sessions |
| M9 | Release: signing, notarization, DMG, Sparkle, Homebrew tap, README | `brew install --cask phin-app/tap/phin` installs a notarized build |
| v2 | Scheduled agent runs (Beta), `Notification` hook ("waiting for you"), keep awake while an app runs (process picker), lid-close sound and wake summary, phone notifications, CPU °C, settings export | — |
| v3 | Linux daemon and tray, then Windows | — |

## 17. Out of scope

Trigger rule engine, gaming and streaming tools, keyboard cleaning, virtual or headless displays, mouse jiggling or "stay active", fan control, disk keep-alive, Wi-Fi tools, a Mac App Store build.

## 18. Open questions (verify before building)

- **Q1 Lock on close.** There is no public "lock now" API. Plan: display sleep plus macOS "require password immediately". Check that setting during onboarding (`sysadminctl -screenLock status`) and offer to open Lock Screen settings. A private-API fallback stays off by default.
- **Q2 Battery temperature units** from `AppleSmartBattery` on Apple Silicon and Intel.
- **Q3 Agent tools and sandboxes.** Codex: current hook / notify options, and whether its sandbox blocks Unix sockets. Claude Code: confirm hooks run outside its sandbox.
- **Q4 Scheduled runs:** where Claude Desktop routines and Codex automations store their schedules, and whether reading them is allowed.
- **Q5 Windows:** whether changing the lid action needs admin on common setups.
- **Q6 Names:** bundle ID (reverse-DNS of a domain you own), final GitHub org.
- **Q7 `pmset -a disablesleep`** on every macOS 26.x release; test each new beta.
- **Q8 Cursor:** hook config location and events.
- **Q9 Quiet check:** the notify key for assertion changes, and whether browsers hold an assertion during downloads (if not, the network check covers it).

## 19. Notes for coding agents working in this repo

- Read this file first. The rules in §1 override any feature idea.
- New behavior goes into `phin-core` with tests first; keep the Swift and CLI layers thin.
- Don't add a dependency without saying why in the PR; prefer the standard library and system frameworks.
- Keep the helper tiny. Every new privileged action needs a matching restore path and a test.
- Every user-visible string goes through localization. Keep the words plain.
- Never print to stdout from `phin hook`. Never block an agent.
- Before calling a milestone done, run the tests and the matching manual checklist items, and record the results in the PR.

---

## Appendix A. App icon and menu bar glyph

### App icon (1024 × 1024 canvas, squircle `x=100 y=100 w=824 h=824 rx=185`)

Five flat shapes, no gradients. Export each color group as its own layer for Icon Composer.

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">
  <rect x="100" y="100" width="824" height="824" rx="185" fill="#6B4630"/>              <!-- background -->
  <g fill="#F3E8D8">                                                                     <!-- phin -->
    <rect x="492" y="214" width="40" height="30" rx="10"/>                               <!-- knob -->
    <path d="M392 294 C392 254 448 236 512 236 C576 236 632 254 632 294 Z"/>              <!-- lid -->
    <path d="M397 306 H627 L611 424 Q609 434 599 434 H425 Q415 434 413 424 Z"/>           <!-- chamber -->
    <rect x="322" y="446" width="380" height="36" rx="18"/>                              <!-- plate -->
  </g>
  <path d="M362 494 H662 L648.7 680 H375.3 Z" fill="#2A170C"/>                           <!-- coffee -->
  <path d="M375.3 680 H648.7 L642 774 Q640 804 610 804 H414 Q384 804 382 774 Z" fill="#F3E8D8"/>  <!-- condensed milk -->
</svg>
```

| Look | Background | Phin + milk | Coffee |
|---|---|---|---|
| Default | `#6B4630` | `#F3E8D8` | `#2A170C` |
| Dark | `#1C130E` | `#EADCC8` | `#7A5238` |
| Clear | system glass | white 92% | white 38% |
| Tinted | grayscale layers; the system tints them | light | mid |

### Menu bar glyph (template image, 24 × 24 grid, shown at 18 pt)

Phin plus an empty glass; add one coffee path for the fill level and the drop while brewing (§6.8). Eight template images in all: off, empty with drop, 1/5–3/5 with drop, 4/5, full.

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#000">
  <rect x="11" y="2.2" width="2" height="1.4" rx="0.5"/>
  <path d="M8.4 5.6C8.4 4.3 10 3.5 12 3.5s3.6 .8 3.6 2.1z"/>
  <path d="M8.6 6.5h6.8l-.6 3.5q-.05 .4-.45 .4h-4.7q-.4 0-.45-.4z"/>
  <rect x="5.8" y="11.1" width="12.4" height="1.5" rx=".75"/>
  <path d="M8.25 14.35h7.5l-.55 5.45q-.08 .55-.65 .55h-5.1q-.57 0-.65-.55z"
        fill="none" stroke="#000" stroke-width="1.3" stroke-linejoin="round"/>
  <!-- coffee, one of the levels below (this one is 2/5) -->
  <path d="M8.62 18.06H15.38L15.2 19.8Q15.12 20.35 14.55 20.35H9.45Q8.88 20.35 8.8 19.8Z"/>
  <!-- drop, while brewing -->
  <path d="M12 15.35C12.42 15.85 12.72 16.2 12.72 16.66A.72 .72 0 1 1 11.28 16.66C11.28 16.2 11.58 15.85 12 15.35Z"/>
</svg>
```

Coffee path for each level: `M{left} {top}H{right}L15.2 19.8Q15.12 20.35 14.55 20.35H9.45Q8.88 20.35 8.8 19.8Z`

| Level | top | left | right |
|---|---|---|---|
| 1/5 | 18.88 | 8.71 | 15.29 |
| 2/5 | 18.06 | 8.62 | 15.38 |
| 3/5 | 17.24 | 8.54 | 15.46 |
| 4/5 | 16.42 | 8.46 | 15.54 |
| full | 15.60 | 8.38 | 15.62 |

Drip motion, with the origin at the drop's tip: grow from 25% to full size in place, hold, fall straight down, then shrink to 60% while fading out. The fall depends on the level, so the drop just reaches the coffee: 2.6 units (empty), 1.8 (1/5), 1.0 (2/5), 0.4 (3/5). One cycle is 3 s: grow 0–30%, hold to 45%, fall to 68%, fade by 72%, then nothing until the next drop.
