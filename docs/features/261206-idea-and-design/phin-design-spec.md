# Phin v1 product spec and implementation plan

*Close the lid. Keep it brewing.*

| | |
|---|---|
| Status | **v1.0.3 · 6 Dec 2026 · implementation handoff** |
| Idea | [Phin idea](phin-idea.md) |
| Design | [Interactive HTML preview](phin-design.html). The preview simulates power, permission, and safety states. |
| Build order | [Implementation plan](#16-implementation-plan) |
| Repo | `github.com/phin-app/phin` (org name to claim) |
| License | MIT |
| Platforms | macOS 14+ first (Liquid Glass on macOS 26), then Linux, then Windows |

Phin is a macOS menu bar app that keeps the Mac awake for a download, render, presentation, or agent task. The first launch offers a one-hour session in one click. Supported MacBooks can stay awake with the lid closed after macOS approval and safety checks.

The name comes from the *phin*, the Vietnamese drip coffee filter: slow drip, all-night awake.

Use the [HTML mockup](phin-design.html) for layout and copy, this spec for native behavior, and the [implementation plan](#16-implementation-plan) for delivery. The repository currently contains the design and documentation. Native power behavior still needs physical verification.

---

## 1. Principle #1: lightweight, for every user

Every feature, PR and dependency is checked against these rules. If a change breaks one, it does not ship.

1. **The menu stays small.** The menu shows the main action, duration, and whether the user can close the lid. Preferences live in Settings.
2. **Works on first run.** The default lid-open session starts before any setup or permission prompt. Ask for macOS admin approval when the user chooses lid-closed setup. Developer tool installation has its own opt-in.
3. **Resource budget.** Keep the app bundle under 10 MB, idle memory under 30 MB, and idle CPU near zero. React to power, heat, lid, display, and process-exit events. Use one timer for the next engine deadline. While active, update the menu bar countdown at minute boundaries, sample battery temperature every 60 seconds, and check for quiet every 30 seconds when enabled. Renew a helper grant only while Phin needs a power override. Agent detection polls every 15 seconds when enabled. Pause the brewing animation when the menu bar is hidden (§6.8).
4. **Opt-in** for anything that needs extra permission or touches other apps: scheduled agent runs, the MCP server, adding hooks or skills to agent tools, the agent watch.
5. **Not doing:** gaming tools, keyboard cleaning lock, virtual displays, mouse jiggling, fan control.

## 2. Who it is for

- **Everyday user.** Wants the download, render, export or video to keep going with the lid closed. Never opens Settings. Reads plain words, not "assertions" or "sessions".
- **AI agent user.** Runs Claude Code, Codex, Cursor and similar. Wants the Mac awake exactly while agents work, safely, even in a bag.
- **Developer / automation.** Uses the same menu. Settings > Automation opens developer tools directly, with CLI installation, MCP, hooks, and skills. Settings > AI agents controls access and time limits.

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

The mockup shows the primary screens. Localize the native app in English and Vietnamese. Use the same menu and Settings window for everyone.

### 4.1 Screens

| Surface | What it does |
|---|---|
| Menu bar icon | Template glyph drawn from the app icon (Appendix A). Off: empty glass, nothing else. During a session the glass fills drop by drop and a pill beside it counts down, e.g. `[glass] 00:59` (§6.8). |
| Menu — off | **Keep awake for 1 hour**, with a duration picker, access to lid-closed setup when available, and one **Settings…** entry. |
| Menu — awake | Time remaining, confirmed lid status, **+30 min**, and **Stop keeping awake**. Show the reason and stop action for each active agent. |
| Lid-closed setup | Contextual macOS approval when the user chooses **Set up…** for lid-closed use. |
| Agent asks | Reason, requested time, and the mode Phin can grant. **Allow this time**, **Always allow**, or **Don't allow**. |
| First launch | A hint about where to find Phin and a **Keep awake for 1 hour** button. |
| All settings | Tabs: Safety, AI agents, Automation, General, About (§4.2). About has version, updates, "Support Phin" (Sponsor on GitHub, Buy me a coffee) and links (source, report a problem, what's new, MIT License). |
| Control Center & widgets | macOS 26 Control Center control; small and medium desktop widgets. |
| App icon | A phin on a glass of cà phê sữa: five flat shapes, three colors, in Default, Dark, Clear and Tinted looks (Appendix A). Build it in Icon Composer from flat layers; macOS 26 adds the glass shine. |

### 4.2 Settings: what each control does

| Control | Where | Default | Meaning |
|---|---|---|---|
| Keep awake with the lid closed | Safety | on, subject to approval | Allows lid-closed use once the helper is approved and current conditions permit it. |
| Allow agent requests | AI agents | on | Turning this off denies recognized agent requests with exit 3. Other CLI callers use the one-time approval rule. |
| Turn off the screen and lock | Safety | on | With this setting on, lid-closed use requires the Mac to ask for a password immediately after the display turns off. |
| Allow lid-closed use only while plugged in | Safety | off | Lid-closed mode works only on power (§6.4). |
| Stop at battery level (lid open) | Safety | 20% | 10–50% in 5% steps. |
| Stop at battery level (lid closed) | Safety | 30% | 20%, 30%, 40%, or 50%. |
| Stop when my Mac gets (lid open) | Safety | Hot | Warm, Hot, or Very hot. |
| Stop when my Mac gets (lid closed) | Safety | Warm | Warm or Hot. |
| Stop if battery temperature exceeds | Safety | 45 °C | 40, 45, or 50 °C. |
| Stay awake for at most | Safety | 12 hours | 4 / 8 / 12 / 24 hours, or No limit (applies only while on power). |
| Lid closed on battery, at most | Safety | 4 hours | 1 / 2 / 4 hours. |
| Use Low Power Mode on battery | Safety | on | With the lid closed on battery, turn Low Power Mode on; restore it after. |
| Per-agent permission and time limit | AI agents | Ask me first · 8 hours | Ask me first, Always allow, or Never. Time limits are 1, 2, 4, 8, or 12 hours. |
| Notice agents automatically | AI agents | off | The agent watch (§6.5). |
| Let agents use lid-closed mode | AI agents | on | Agents still follow the user's battery, heat and time limits. |
| Command-line tool | Automation | — | Shows where `phin` is installed; install button for DMG installs (§9). |
| MCP server | Automation | off | §8.3. |
| Claude Code hooks | Automation | off | Add or remove hooks explicitly (§8.1). |
| Phin skill for agents | Automation | — | Buttons: Add to Claude Code, Add to Codex (§8.4). |
| Open Phin when I log in | General | on | `SMAppService.mainApp`. |
| Language | General | macOS language | English or Tiếng Việt; English if neither. |
| When a session ends | General | Sleep as usual | Choose what happens when the last session finishes. |
| Show time left in the menu bar | General | on | The countdown pill (§6.8). Off: only the glass fills. |
| Animate the coffee drip | General | on | A drop falls every 3 s in the menu bar while brewing (§6.8). Off: the drop stays still. |
| Show battery temperature | General | off | Battery temperature next to the icon while Phin is keeping the Mac awake (§4.4). |
| Keep the screen on | General | off | During your sessions the display stays on too. |
| Stop untimed sessions when my Mac goes quiet | General | off | §6.2. |
| Install updates automatically | About | on | Sparkle. |

Heat words map to `ProcessInfo.thermalState`. Cool is `nominal`, Warm is `fair`, Hot is `serious`, and Very hot is `critical`.

### 4.3 First use

Open the menu on first launch with a short hint about where to find Phin again. A user can start with the default hour and no configuration. Request macOS approval in the lid-closed setup flow when the user chooses **Set up…**. They can dismiss the menu and open it again from the menu bar.

### 4.4 Using the preview

- The HTML simulates lid approval and power changes. Its **Preview condition** selector belongs to the preview, outside the app's menus.
- The temperature setting uses the battery temperature in v1. CPU temperature is a v2 feature.
- The canvas draws Control Center as a single group. Build the three controls individually (§4.6).

### 4.5 Visual language

Build natively in SwiftUI with system components. The HTML uses browser type and translucency to preview SF Pro and Liquid Glass.

| Token | Value | Use |
|---|---|---|
| Accent | `#6F4E37` coffee brown | primary buttons and switches that are on |
| Accent text on dark | `#D4B08C` | accent-colored text in dark mode (keeps 4.5:1) |
| Link | `#5A3E2B` (hover `#3F2B1E`) | text links in light mode |
| Text | `#1C1917` / `#44403C` / `#57534E` | primary / secondary / tertiary on light glass. In dark mode use the system label colors. |
| Warning | system orange | the countdown pill and inline message during a safety warning |
| Font | SF Pro (system), monospaced digits for times and percentages | window title 18 pt semibold · awake title 21 pt · welcome and About title 25 pt · body 14–15 pt · secondary 13 pt · menu bar pill 12 pt |
| Radius | everyday popovers 24 pt · primary controls 13 pt | |
| Spacing | 18 pt panel padding, 14 pt between groups | |
| Targets | ≥ 44 pt for anything clickable | |

- **Glass.** Use system Liquid Glass where the deployment target supports it, with a SwiftUI material fallback on earlier macOS versions. Popovers, Settings, and widgets share the translucent treatment. The wallpaper and 62% tint illustrate the effect in the mockup. Verify legibility in light and dark appearance and with Reduce Transparency enabled.
- **Icons.** SF Symbols for UI glyphs, and the Phin glyph (Appendix A) for the brand.
- **Motion.** Only the menu bar drip (§6.8). Follow Reduce Motion everywhere.
- **Words.** Use "Keep awake", "Stop keeping awake", "Keep the lid open", and "You can close the lid".

### 4.6 Screen by screen

Exact copy is in quotes. `{…}` marks text that changes.

**Menu — off** (popover, 380 pt wide)

- Header with the Phin icon, "Phin", and "Settings…".
- Primary button "Keep awake for 1 hour". The disclosure beside it offers "30 minutes", "1 hour", "2 hours", and "No timer". The button reflects the selected duration. For “No timer”, show "Phin still follows your safety limits."
- "Keep awake with the lid closed" shows whether setup is available or a condition prevents it. Show "Set up…" when approval is needed.
- After a safety stop, show the reason near the start button. Disable starting if the current safety checks would prevent it.

**Menu — awake**

- "Your Mac is awake" and "{time left}" appear after macOS confirms the applied power effect. Keep the countdown and lid status close together. Use a green lid icon with the text "You can close the lid" for verified readiness.
- Show "You can close the lid" only while lid-closed use is verified for the current session. Otherwise show "Keep the lid open" with the reason and a relevant action when available. Recheck when power, permission, or safety conditions change.
- Show "+30 min" for a timed session the user started. "Stop keeping awake" ends every session, skips the grace period, and allows normal sleep. Each active agent gets a row with its reason and a separate stop action.
- During a safety warning, show the reason, remaining time, and next action when one applies. For example, "Phin will stop in 1 minute. Battery is low. Plug in to keep going."
- During the grace period, show "Normal sleep resumes in {time left}."

**Lid-closed setup**

- "Keep awake with the lid closed" explains that macOS needs approval once.
- "Continue to approval" opens the macOS approval flow. "Not now" returns to the previous view. Any current lid-open session can continue.
- Show "Keep the lid open" while checking or when approval fails. If Lock Screen settings block lid-closed use, explain the immediate-password requirement and offer to open those settings.

**Agent asks** (panel under the menu bar icon, plus a notification with the same buttons)

- Name the agent, show "Keep your Mac awake for {duration}?", and quote the reason.
- Show the mode Phin can grant and the battery limit that applies to that mode. An explicit lid-closed request requires that mode to be available.
- Buttons:
  - **"Allow this time"** (primary): this session only.
  - "Always allow {Codex}": sets the recognized agent to Always allow. Only show this choice when Phin recognizes the agent from verified process ancestry.
  - "Don't allow": the agent gets exit 3.
  - Pending requests expire according to the caller’s approval window (§7).

**First launch** (popover, 380 pt wide)

- App icon, "Welcome to Phin", and "Find Phin in your Mac’s menu bar whenever you want to keep it awake."
- "Keep awake for 1 hour" starts the default session and shows the awake menu.

**All settings** (window, about 760 pt wide and up to 720 pt tall). The title shares a header with five pill-shaped tabs in this order: "Safety", "AI agents", "Automation", "General", "About". Safety opens first. The selected tab uses a light pill and follows keyboard focus. The window fits the selected tab, with the header kept visible when content scrolls. Controls and defaults are in §4.2.
- **Safety:**
  - "Lid closed" shows current readiness and offers "Set up…" when approval is needed. It contains the lid-closed, screen-lock, charger-only, and Low Power Mode settings.
  - Expand "Safety limits" to see the lid-open and lid-closed battery, time, and heat limits together with the battery-temperature limit.
- **AI agents:**
  - Each agent has a permission choice and a time limit. Permission choices are "Ask me first", "Always allow", and "Never".
  - "Agent requests" groups the shared settings.
    - "Allow agent requests".
    - "Notice agents automatically": "Keep your Mac awake while a known agent is working."
    - "Let agents use lid-closed mode": "They still follow your battery, heat and time limits."
- **Automation:**
  - "Developer tools":
    - "Command-line tool" shows "Use phin from Terminal." and "Install CLI" for a DMG install. Once installed, show the executable path.
    - "MCP server": "Lets agents ask Phin directly, without the terminal."
  - "Agent integrations" shows Claude Code hooks and skill actions for Claude Code and Codex. Each action shows the current setup status. "Manage agent permissions" opens the AI agents tab.
- **General** groups login, language, end behavior, display, and quiet detection under "App behavior". "Menu bar" groups the countdown, drip, and battery-temperature settings.
- **About:**
  - App icon (80 pt), "Phin", "Version {1.0.0 (100)}", "Close the lid. Keep it brewing."
  - "Updates": "Check for updates" (then "Phin {1.1.0} is ready" with "Install and restart") and "Install updates automatically".
  - "Support Phin" offers "Sponsor on GitHub" and "Buy me a coffee".
  - Links: "Source code" · "Report a problem" · "What's new" · "MIT License".
  - "Remove Phin…" asks for confirmation and explains that it restores the original sleep settings and unregisters the helper (§6.4).

**Control Center and widgets** (macOS 26 controls; widgets on macOS 14+)
- Controls:
  - "Phin" (toggle), with the subtitle "Awake · {1 hr 12 min left}" or "Tap to keep awake".
  - "Phin +30 min" (button).
  - "Phin lid closed" (toggle).
- Small widget (systemSmall): status, time left and one button, "Keep awake" or "Stop".
- Medium widget (systemMedium): status, the agent line "{Claude Code · Running tests}", "+30 min" and "Stop".

**App icon and menu bar glyph:** Appendix A. Menu bar states and motion: §6.8.

### 4.7 Experience acceptance

| Scenario | Pass condition |
|---|---|
| First-time user | On a clean install, the user starts the default one-hour session with one action from the welcome popover and can stop it from the next screen. |
| Lid approval deferred, refused, or unavailable | A safe lid-open session can continue. The menu says "Keep the lid open" and offers a relevant next action when available. |
| Lid-closed readiness changes | Both the awake menu and the Safety tab reflect the current result. The menu shows "You can close the lid" only after the helper confirms the active override. |
| Safety warning | The menu gives the reason, remaining time, and recovery action when there is one. After a stop, the reason appears on the idle menu. |
| Developer tools | From Settings, Automation is one tab selection away. A clean install leaves MCP, hooks, skills, and automatic agent detection off until explicitly enabled. |
| Keyboard and accessibility | Keyboard users can start, stop, select duration, and navigate Settings. VoiceOver announces lid status and safety changes. The layout fits both English and Vietnamese at the intended sizes. |

## 5. Concepts

- **Session.** A request to stay awake with an owner, deadline when applicable, and requested lid mode. The engine tracks the mode macOS actually applied.
- **Owner.** `user` for a direct app action, including system surfaces. `agent` for a recognized process. `cli` for an unrecognized caller granted one-time approval.
- **Binding.** A recognized agent's session ends with its process. A detached integration without a process to bind can hold a five-minute session lease and refresh it with a heartbeat. A one-time CLI approval has a finite deadline (§7).
- **Awake period.** Starts when Phin first applies a power effect and continues across overlapping sessions, refreshes, and grace. Global time limits apply to the whole period.
- **Policy.** The user's safety limits plus per-agent permission and limits. Agents can never go past them.
- **End action.** What happens when the last session ends: `sleep_as_usual` (default), `lock_screen` or `sleep_now`.
- **Grace period.** After the last session ends normally, hold the previously confirmed power effect for up to three minutes while it remains eligible and within budget. Skip grace for `sleep_now`, safety stops, and "Stop keeping awake".

## 6. Behavior

### 6.1 Session lifecycle

| State | Transition |
|---|---|
| Pending | Approval is required. A valid approval moves the request to Applying. Denial, expiration, or loss of the required caller ends it. |
| Applying | Recheck policy and safety, then ask the platform to apply the requested mode. After acknowledgement, publish Active with the effective mode. An inherited lid preference may fall back to a confirmed lid-open session. |
| Active | The OS has confirmed the power effect. Reevaluate on platform events, deadline, policy changes, and owner exit. |
| Warning | A configured safety stop is imminent. Keep the reason and deadline visible in the menu and CLI, with an optional notification. Return to Active if the condition clears in time. |
| Ended | Release unused power effects. If the last session ended normally, apply the selected end action and any applicable grace. Record the reason in History. |

- A stopped request stays stopped when the same ID refreshes. A fresh Claude Code prompt may request a new session under the same policy (§8.1).
- Keep requested mode, effective mode, and any blocker distinct in the engine snapshot. The menu, CLI, and system controls read that snapshot. Only a confirmed override can produce "You can close the lid".
- Serialize platform events and commands through the engine. If a stop or safety change invalidates a pending platform action, ignore its stale result and release any power effect it acquired.

### 6.2 Stop conditions

| Condition | Applies to | Default |
|---|---|---|
| Time up | sessions with an end time | menu duration, `--for`, `--until` |
| Stopped | any | menu stop actions, `phin off` |
| Owner exited | bound sessions | immediately (process-exit event) |
| Lease expired | unbound sessions | no heartbeat for 5 minutes |
| Agent idle | sessions from the agent watch | no activity for 20 minutes |
| Mac went quiet | your untimed sessions, if turned on | quiet for 10 minutes |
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

- The battery floor applies at or below the chosen percentage. A running session gets a 60-second warning. At start, reject a mode if a safety limit already prevents it. When evaluating lid-closed readiness, use the limits that will apply after closing.
- A heat state at or above the selected threshold, or a battery temperature above its threshold, must persist for three minutes. For a heat warning, try Low Power Mode once when the confirmed helper can apply it and the mode is off. Recheck after three minutes. If the limit still applies, stop after the warning. With the helper unavailable, proceed directly to the warning.
- Count the general time limit across the whole awake period, including grace. On power, use the chosen general maximum or no general maximum. On battery, a no-limit setting uses the 12-hour default. Count actual lid-closed time on battery cumulatively within the same period. Opening the lid or plugging in pauses that counter. The closed-on-battery cap further constrains the general cap.
- Apply the earliest relevant session, agent, or global deadline. Warn 60 seconds before a known global cap without extending it. Refreshes, overlapping sessions, and "+30 min" share the same budget. When a global cap ends the period, automatic requests wait until macOS reports an actual sleep or the user starts a new period from the app. All current safety checks still apply.
- Measure elapsed time and deadlines with the monotonic clock. Use local wall time to interpret `--until` and wall timestamps for display. Preserve the original deadlines across app restarts in the same boot.
- Release the lid-closed override immediately if an applicable lid, power, battery, or thermal reading becomes unavailable, or if the helper loses authority. Show which check failed. Continue with a confirmed lid-open session only if the original request allowed it and current safety checks pass.

### 6.4 Lid-closed mode (macOS)

1. **Check eligibility.** Require a physically verified MacBook and macOS combination, an approved helper, the active desktop account, and valid safety readings. With **Turn off the screen and lock** on, also verify the immediate-password setting. Offer Lock Screen settings when action is needed.
2. **Apply the override.** The signed app requests a short grant from the helper. The helper records the original `disablesleep` and Low Power Mode settings in an atomic, root-owned journal before changing them. It verifies the new setting after every write. Renew only while an eligible session needs an override and the relevant facts remain valid.
3. **Handle the lid.** With no external display, closing the lid turns off the built-in display and macOS applies the user's verified lock setting. When an external display is connected, defer to macOS clamshell behavior and release Phin's lid override. With charger-only mode active, losing power while closed restores normal sleep before requesting sleep.
4. **Restore the settings.** Release when the last eligible session and its grace end, or immediately on app disconnect, expired grant, logout, or fast user switching. A screen lock belonging to the same desktop user can continue. Launch the approved daemon at boot and on helper relaunch to recover any unfinished restoration before accepting another grant. Restore the saved values and confirm readback before clearing the journal. Apply the same restoration sequence before unregistering the helper during "Remove Phin…".

The app crash and hang acceptance target is verified restoration within 10 seconds of losing the app or its renewals. Gate lid-closed support on the [hardware checklist](#m0--prove-lid-closed-operation), including a reboot with a pending journal. When the helper cannot confirm a write or restoration, surface the failure in status and leave the journal available for recovery.

### 6.5 Agents

- **How Phin learns an agent is working**, best first:
  1. Verified Claude Code hooks first. Enable additional hooks after verifying each tool's event and sandbox behavior (§8.2).
  2. The agent calls `phin` or the MCP server itself; the skill tells it how.
  3. Agent watch (opt-in). Phin looks for known agent processes every 15 s: `claude`, `codex`, `cursor-agent`, `gemini`, `opencode`, `aider`, `amp`, `copilot`. "Working" means its CPU time is growing or it has a child process running. After 20 minutes without either, the session ends. An agent waiting at a prompt counts as idle.
- **Who is calling.** Derive the peer UID and PID from the socket. Walk up to 16 parent processes to recognize a known agent. Bind a recognized agent to its verified PID and process start identity so PID reuse cannot inherit a request. A supplied `PHIN_AGENT` label can help describe a request. Saved approval requires recognized ancestry.
- **Permissions.** Recognized agents use their own Always allow, Ask me first, or Never setting. The default is Ask me first with an eight-hour limit. Users can change the limit and the shared permission for agents to use lid-closed mode. Unrecognized callers can receive one-time approval (§7).
- **Reason.** Require a nonempty reason from agents and unrecognized callers. Direct controls in the app can start without one. Hooks derive a short reason from the project directory name.
- Scope start IDs, heartbeat, and stop to the requesting owner. Recognized agents use their verified process identity. For approved unrecognized CLI callers, use the verified invoking process as the scope so subsequent commands from the same shell can manage that session. The deadline still applies after the original `phin on` process exits. Only direct app controls can stop all owners or approve a request. Agent policy governs Phin requests from cooperative processes running under the current account.

### 6.6 Scheduled agent runs (v2, Beta, opt-in)

Read names and times from opted-in local agent schedules. Wake the Mac a few minutes early, keep it awake until the run ends, and apply the end action. Verify the schedule source and wake behavior in v2 (§18).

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
| Awake with no known deadline | 3/5, steady | falls | `∞` |
| Safety stop coming (60 s warning) | as before | as before | turns amber and shows the time to the stop |

The drop is what tells "brewing" from "off" when the pill is hidden: an empty glass with a drop has just started; an empty glass without one is off.

- The countdown uses the latest known end time, capped by active limits. If work continues without a known deadline, the item switches to `∞`.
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
phin hook    claude-code                     # reads event metadata on stdin
phin hooks   install | uninstall claude-code
phin mcp                                      # MCP server over stdio, when turned on
phin doctor                                   # checks app, helper, socket, hooks, settings
phin version
```

- **Durations:** `90s`, `30m`, `2h`, `1h30m`. `--until HH:MM` means the next time it is that local time.
- **Caller and reason.** A start from a recognized agent or an unrecognized caller requires `--reason`. Missing or blank reasons return exit 2. `--pid` can bind a request to a verified process owned by the same UID while retaining the original caller's permissions. Repeating an owned `--id` refreshes within the original limits.
- **Recognized agent approval.** For Ask me first, `on` waits up to `--wait` seconds (default 30) or until the request expires. If still pending, exit 4. A later approval can start the request within five minutes of submission while the same verified process is alive.
- **Unrecognized caller approval.** Offer Allow this time or Don't allow. The request expires when the CLI disconnects or its wait ends. On approval, apply the requested duration or one hour by default, subject to safety limits. Exit 4 at the wait deadline with a message that the request has expired.
- **Lid mode.** `--no-lid` requests lid-open operation. `--lid` succeeds only if the closed-lid override can be applied. An unavailable explicit request returns exit 5. With an inherited preference, return the confirmed lid-open result and the reason to keep the lid open.
- **`phin run`** always runs the command and returns its exit code. If Phin is unavailable or the request is denied, print one warning to stderr. Release the wrapped command's session when the child exits.
- **`phin off` and `heartbeat`.** Apply to sessions owned by the caller. `--all` stops all of that caller's sessions. Heartbeats renew only accepted unbound leases.
- **App startup.** Interactive CLI commands can start the app in the background and wait for its socket for up to five seconds. Hooks use the existing socket with a short deadline (§8.1).

### 7.1 Exit codes

| Code | Meaning |
|---|---|
| 0 | OK |
| 1 | Error |
| 2 | Usage error (bad flag, missing reason) |
| 3 | Denied (agent set to Never, user said no, AI agents off, or stopped by you) |
| 4 | Approval wait elapsed. The response states whether the request is still pending or expired. |
| 5 | Requested power mode or Phin is unavailable. |

### 7.2 JSON

`phin on --for 6h --reason "run test suite" --json` from an agent, lid closed on battery:

```json
{ "session_id": "claude-7f3a", "state": "active",
  "owner": { "kind": "agent", "name": "Claude Code", "pid": 4242 },
  "reason": "run test suite", "bound_to": "process",
  "ends_at": "2026-12-06T13:00:00+07:00", "lid_closed": true,
  "capped": { "reason": "max_time", "detail": "lid closed on battery: at most 4 hours" } }
```

`capped` is `null` when the requested duration was granted. `bound_to` is `process`, `lease`, or `null` for a direct user session or an approved CLI session with a deadline. `lid_closed` reports the applied ability to keep the Mac awake with the lid closed. When an inherited preference falls back, return `lid_closed: false` with a `lid_blocker` reason and detail.

`phin status --json`:

```json
{ "awake": true, "lid": "closed", "lid_closed": true, "lid_blocker": null, "external_display": false,
  "power": { "source": "battery", "percent": 64, "battery_temp_c": 31.4, "low_power_mode": true },
  "thermal": "nominal",
  "sessions": [
    { "session_id": "user-1", "owner": { "kind": "user" }, "ends_at": "2026-12-06T08:24:00+07:00" },
    { "session_id": "claude-7f3a", "owner": { "kind": "agent", "name": "Claude Code" },
      "reason": "run test suite", "state": "active" } ],
  "stopping": { "in_s": 60, "reason": "battery_floor", "detail": "battery at 30%, your limit with the lid closed" },
  "last_stop": { "at": "2026-12-06T02:10:00+07:00", "reason": "heat", "detail": "warm for 3 minutes with the lid closed" } }
```

`stopping` and `last_stop` are `null` when there is nothing to report. Stop reasons include `timer`, `user_stop`, `owner_exited`, `lease_expired`, `agent_idle`, `quiet`, `battery_floor`, `heat`, `battery_temp`, `max_time`, `power_lost`, `agent_limit`, `policy`, and `safety_reading_unavailable`.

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

- Key an automatic session by verified Claude process identity, `session_id`, and `prompt_id`. Require both IDs on start. `UserPromptSubmit` creates or refreshes the matching request, using the project directory name in the reason. A duplicate event cannot revive a stopped request or reset its deadline. [Claude Code hook inputs](https://code.claude.com/docs/en/hooks#common-input-fields)
- A `Stop` event ends just the matching prompt. `SessionEnd` ends requests for the matching process and Claude session. Owner exit is the backstop. Install hooks on versions whose runtime payloads pass the event checks in M5. The explicit CLI works when `prompt_id` is absent.
- A turn waiting on a permission prompt stays subject to the same caps. A separate waiting state belongs to v2.
- The hook writes no stdout, always exits 0, and targets under 200 ms. It submits to the existing app with bounded I/O and returns immediately while approval is pending.
- Verify where the hook runs and whether the installed sandbox permits the socket. If an interactive sandboxed command needs an exception, offer an opt-in for the Phin socket path alone.

### 8.2 Codex, Cursor and others

Use explicit CLI or MCP calls, or opt-in agent detection. Verify each agent's events, version, config, and socket access before exposing an automatic hook installer (§18).

### 8.3 MCP server (`phin mcp`, off by default)

| Tool | Input | Result |
|---|---|---|
| `phin_keep_awake` | `reason` (required), `minutes?`, `lid_closed?` | session JSON |
| `phin_heartbeat` | `session_id` | ok |
| `phin_release` | `session_id` | ok |
| `phin_status` | — | status JSON |

Turn on MCP in Settings > Automation. The MCP process goes through the same caller, permission, and safety checks as the CLI. Bind to the recognized agent process when available. With MCP turned off, `phin mcp` answers calls with an error that points to Automation.

### 8.4 Agent skill

Ship `integrations/skill/SKILL.md`. Settings > Automation has buttons to add it to Claude Code and Codex. The skill tells agents to:

- run `phin on --for <estimate> --reason "<what>"` before work likely to take more than ~5 minutes, and `phin off` when done;
- send `phin heartbeat` only if `phin on` reported `"bound_to": "lease"`;
- check `phin status --json` during long work, and if `stopping` is set, save work and tell the user.

### 8.5 macOS system surfaces

- **App Intents:** Keep awake (with a duration), Stop, Toggle. Used by Shortcuts, Spotlight and Siri.
- **Widgets:** small (status and toggle) and medium (status, agent line, "+30 min", Stop). Interactive, through App Intents.
- **Control Center** (macOS 26): a keep-awake toggle with a status subtitle, a "+30 min" button, and a separate lid-closed control. Each routes to the same engine.

## 9. Architecture

```mermaid
flowchart LR
    Controls["Menu, Settings, widgets, App Intents"] --> Host["Swift macOS host"]
    Caller["CLI, hooks, MCP"] <-->|"JSON-RPC over Unix socket"| Host
    Host <-->|"Commands, facts, effects via UniFFI"| Core["Rust session engine"]
    Host <-->|"XPC with code-signing checks"| Helper["Root power helper"]
```

- **`phin-core` (Rust).** One engine owns session and approval policy, safety, deadlines, and the status snapshot. It takes commands and platform facts, emits effects, and consumes their results. The clock, storage, and power calls enter through replaceable boundaries. Unit tests can supply fakes.
- **macOS host (Swift).** Embeds the engine through UniFFI. This adapter gathers macOS events, applies power effects, and reports outcomes. SwiftUI renders the engine's snapshot. Settings, notifications, App Intents, widgets, and Control Center submit commands to the same engine.
- **Protocol.** Use a Rust JSON-RPC 2.0 dispatcher with one JSON message per line on a per-user Unix domain socket. The socket adapter attaches verified platform peer metadata before the dispatcher handles the command. Direct UI and notification approvals and policy writes use the app-owned path.
- **PhinHelper (Swift, root LaunchDaemon via `SMAppService.daemon`):**
  - Expose acquire, renew, release, and status for the narrowly scoped power override, plus a fixed `sleepNow` operation. Use connection-bound grants and independently enforce expiry.
  - Verify the app's code signing requirement and that its UID owns the active desktop session before accepting or renewing a grant. Serialize restoration and new grants. [Apple's XPC signing API](https://developer.apple.com/documentation/foundation/nsxpcconnection/setcodesigningrequirement(_:))
  - Restrict privileged changes to the supported power operations and their verified restore paths (§6.4). Scheduled wake belongs to v2.
- **`phin` CLI (Rust):** a thin socket client; hook and MCP modes are subcommands. No async runtime: plain blocking socket I/O.
- **Bundle layout:**
  - CLI at `Phin.app/Contents/Helpers/phin`. Not `Contents/MacOS`: on a case-insensitive disk, `phin` would clash with the app's own `Phin` executable.
  - Helper binary in `Contents/MacOS/PhinHelper`, its plist in `Contents/Library/LaunchDaemons/`.
  - Widgets in `Contents/PlugIns/PhinWidgets.appex`.
- **CLI install.** The Homebrew cask links `phin`. For DMG installs, Settings > Automation > Install CLI requests admin authorization for the fixed `/usr/local/bin/phin` link. Keep this operation separate from the power helper.
- **Socket and files:**
  - macOS: `~/Library/Application Support/Phin/` holds `phin.sock`, `settings.json`, `sessions.json` and `history.jsonl` (capped at seven days or 1 MB). If the socket path exceeds the platform's byte limit, use a short path in a verified user-owned private runtime directory.
  - Linux: `$XDG_RUNTIME_DIR/phin.sock`, `$XDG_CONFIG_HOME/phin/`.
  - Windows: named pipe `\\.\pipe\phin`, `%APPDATA%\Phin\`.
- **JSON-RPC methods.** Expose `session.start`, `session.stop`, `session.heartbeat`, `session.list`, `status.get`, and `status.subscribe` on the caller socket. Keep approvals and policy changes on the app-owned path.
- **Restarts.** Recover any outstanding helper restoration first. Within the same boot, revalidate saved approved sessions against owner identity, original deadlines, current safety, and the remaining awake budget before reacquiring power effects. Pending approvals expire when the app exits. After reboot, end the saved sessions and recover power settings before accepting new work.

## 10. Platform notes

### macOS

| Need | API | Root? | Event or poll |
|---|---|---|---|
| Keep awake (idle) | `IOPMAssertionCreateWithName`: `PreventUserIdleSystemSleep`, plus `PreventUserIdleDisplaySleep` for "Keep the screen on". Name = `Phin: <reason>`, visible in `pmset -g assertions` | no | — |
| Lid-closed awake | `pmset -a disablesleep` with verified readback and restoration | yes (helper) | — |
| Lid state | Validate IOPMrootDomain notifications and `AppleClamshellState` initial reading in M0 | no | event |
| External display | `CGGetActiveDisplayList` + `CGDisplayIsBuiltin`; `CGDisplayRegisterReconfigurationCallback` | no | event |
| Display off | `pmset displaysleepnow` | no | — |
| Battery % and power source | `IOPSCopyPowerSourcesInfo` + `IOPSNotificationCreateRunLoopSource` | no | event |
| Battery temperature | IORegistry `AppleSmartBattery` → `Temperature`, with units verified on release hardware | no | 60 s, only during a session |
| Thermal state | `ProcessInfo.thermalState` + `thermalStateDidChangeNotification` | no | event |
| Low Power Mode | read: `ProcessInfo.isLowPowerModeEnabled` (+ power-state notification); set: `pmset -b lowpowermode 1/0` | set: yes | event |
| Owner process exit | `DispatchSource.makeProcessSource(.exit)` and process start identity | no | event |
| Caller identity | `getpeereid` and `LOCAL_PEERPID` on the socket, plus Darwin process metadata for ancestry and start identity | no | per call |
| Agent watch (opt-in) | `proc_listallpids`, `proc_pidpath`, `proc_pidinfo` CPU time | no | 15 s, only when on |
| Quiet check | `IOPMCopyAssertionsByProcess`, `host_statistics(HOST_CPU_LOAD_INFO)`, and `getifaddrs` byte counters | no | 30 s, only during opted-in untimed sessions |
| CPU °C (display only, v2) | private IOHID sensors; hidden if unavailable | no | 30 s, only while the menu is open |
| Liquid Glass | SwiftUI `glassEffect` on macOS 26; `.ultraThinMaterial` on 14–15 | — | — |

### Linux (v3)

- **Lid and sleep:** logind D-Bus `Inhibit("handle-lid-switch:sleep:idle", "Phin", reason, "block")`. Holding the returned file descriptor keeps the inhibitor. Usually no root for the active local session (polkit defaults; verify per distro).
- **Battery and heat:** UPower D-Bus (events), `/sys/class/power_supply`, `/sys/class/thermal`.
- **UI:** tray icon (StatusNotifierItem) and a small popover.

### Windows (v3)

- **Idle:** `SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED [| ES_DISPLAY_REQUIRED])`.
- **Lid:** set the lid-close action to "Do nothing" for AC and DC (`PowerWriteACValueIndex` / `PowerWriteDCValueIndex` on `GUID_LIDSWITCH_ACTION`, then `PowerSetActiveScheme`), and restore the old values after. Verify administrator requirements in v3 (§18).
- **Battery and heat:** `GetSystemPowerStatus`. Temperature data is limited, so rely on the battery and time rules.

## 11. Security and privacy

- The helper checks signing and the active desktop UID on each connection. It runs fixed power commands with fixed argument shapes and keeps the restoration journal root-owned.
- Create the caller socket with mode `0600` in a private directory and verify the peer's UID. Scope each request to its authenticated owner. Approvals and settings changes come from the app.
- Agent rules govern cooperative software requesting time through Phin. The desktop account retains control over its own processes.
- Keep history local. In-app network requests are limited to Sparkle's optional update checks.
- Read only the event name, `session_id`, `prompt_id`, and the project directory name from hook metadata. Discard prompt and transcript fields. Scheduled runs in v2 use names and times only.
- Version `settings.json`, validate it on load, and use atomic writes for durable settings and session snapshots.

## 12. Performance budget

| Metric | Target |
|---|---|
| App bundle | < 10 MB (strip, LTO, no async runtime in the CLI) |
| RAM, idle | < 30 MB |
| CPU, idle | ~0% with default settings and automatic agent detection off |
| CPU, active session | < 0.5% average |
| Menu bar drip | < 0.1% CPU average; no frames while paused |
| `phin on` round trip | < 50 ms for an already authorized lid-open request with the app running |
| Hook handler | < 200 ms, silent |

## 13. Localization and accessibility

- English and Vietnamese at launch (String Catalog). Every user-facing string is localizable, CLI messages included.
- Provide 44 pt hit targets for designed controls, visible keyboard focus, VoiceOver labels for glyph-only actions, switch semantics, and text contrast of at least 4.5:1 on glass.
- Verify the duration menu and all five pill tabs by keyboard. Announce changes to lid state and safety warnings through VoiceOver.
- Use plain words such as "Keep awake" and "Stop keeping awake".

## 14. Distribution and updates

- Developer ID signing, notarization (`notarytool`), stapled DMG on GitHub Releases.
- Homebrew cask in `phin-app/homebrew-tap` first; the official cask later.
- Sparkle 2 with an EdDSA-signed appcast on GitHub Releases.
- GitHub Actions: build and test on every PR; sign, notarize and release on tags.
- Not on the Mac App Store: the App Store sandbox doesn't allow the privileged helper.

## 15. Testing

- **Core.** Use a fake clock and power adapter for starts, application failures, stops, grace, warning recovery, and timer boundaries. Include overlapping sessions, refresh at the cap, sleep and wake, missing observations, and restart with a reused PID.
- **CLI.** Use golden tests for output and exit codes, controlled process trees for caller recognition, and a wrapped command to check exit propagation. Test the two approval deadlines, explicit lid errors, fallback reporting, and cancellation.
- **Platform.** Check real app ↔ CLI IPC, rejected peers, helper journal recovery after partial writes, lost renewals, and a concurrent stop during apply. Exercise the signed helper path on a test Mac.
- **Experience.** Walk §4.7 on the native build in English and Vietnamese. Check the smallest supported display, light and dark appearance, Reduce Motion, Reduce Transparency, keyboard navigation, and VoiceOver.
- **Hardware.** Record model, chip, exact macOS build, current power source, connected displays, and the outcome per check in M0 and M4. Run the full checklist for each hardware and macOS range where lid-closed mode will be enabled.

## 16. Implementation plan

Start with the physical power behavior. Build a thin end-to-end lid-open slice next, then production lid safety, then one agent integration. Each milestone has a demo and a recorded verification result. The HTML demonstrates the design. Native acceptance uses the built app.

### M0 — Prove lid-closed operation

Use a minimal signed Swift app and bundled helper on a real MacBook. The first candidate is the workspace's M2 Pro MacBook Pro. Confirm that macOS reports **Battery Power** before the closed-lid run. Establish the original power values and a recovery path before exercising failure cases.

| Check | Pass condition |
|---|---|
| Closed-lid work | With a confirmed battery source and no external display, a timestamped workload runs for 30 minutes with the lid closed. Confirm the built-in display powers off. |
| Authentication | Reopen promptly with the immediate-password setting enabled and confirm authentication is required. Repeat with a longer password delay to verify Phin's blocker. |
| Restoration | Normal stop restores and verifies the exact previous values. An app crash and loss of renewals each restore those values within 10 seconds. |
| Helper restart and reboot | A restarted helper recovers a pending journal. A reboot with a pending journal restores settings before the app starts. |
| Desktop ownership | Screen lock preserves the active account's valid override. Logout and fast user switching release it. |

Record evidence for each check. Use a signed test identity and a bounded test session. If the proof fails, record the blocker before promoting any helper code. Keep the lid-open production slice available while lid-closed support remains gated.

### M1 — Scaffold the production targets

Create the Cargo workspace for `core`, `cli`, and `ffi`, plus an XcodeGen project for `Phin`, `PhinHelper`, and `PhinWidgets`. Pin the toolchain, choose provisional signing identifiers for development, and keep the existing MIT license.

**Done when** a clean checkout builds the local app, and macOS CI runs the Rust tests and Xcode build with documented commands.

### M2 — Build the first path through menu, engine, and CLI

Connect the SwiftUI welcome and menu to one Rust engine through UniFFI. Implement a manual one-hour lid-open session, confirmed IOKit assertion, stop, expiry, and `phin status`. Use the same snapshot for the menu and the CLI.

**Done when** a user can start from the menu on a Mac without admin approval, see the active assertion in `pmset -g assertions`, read the same state with `phin status`, and observe the assertion disappear on manual stop and expiry. Inject an assertion failure and verify the UI and CLI report it.

### M3 — Implement shared session and safety behavior

Add durations, overlapping sessions, cap tracking, grace, end actions, local History, and same-boot recovery. Build policy transitions around a fake clock first, then connect lid-open power and thermal observations. Add CLI parsing and transport tests for the remaining commands as their policy paths become available.

**Done when** the engine tests cover every stop condition and cap, including overlapping sessions, a missed read, recovery during a warning, stale apply completion, and persistence across app restart. Reboot ends saved sessions.

### M4 — Add production lid-closed mode

Implement the verified helper, approval and lock readiness, readback, renewable grants, and restoration. Connect the stricter limits to current lid, display, battery, and heat readings. Implement the awake, setup, fallback, warning, and stopped UI states.

**Done when** the production build repeats M0 and passes charger disconnect with the lid closed, external display changes, recoverable battery and heat warnings, and missing-sensor release. Verify that the engine can fall back to lid-open operation for an inherited preference and returns unavailable for an explicit lid-closed request.

### M5 — Prove the Claude Code and CLI approval paths

Finish `phin on`, `off`, `run`, and approval handling. Implement verified caller scope, reasons, per-agent permissions and deadlines, and the Agent asks panel. Install the first verified Claude Code hooks through Automation and prove that a real prompt starts and stops a session.

**Done when** CLI output and exit codes match §7, including exit 5 for an unavailable `--lid` request. One-time approval expires with an unrecognized caller's wait, and a recognized request can be approved within five minutes while its process lives. On a supported Claude Code version, verify hook silence, latency, duplicate delivery, an older prompt's late stop, and process exit. Verify the explicit CLI fallback on payloads without a prompt ID.

### M6 — Complete the everyday app and Settings

Deliver the five pill tabs, Settings persistence, native materials, the original Phin icon, and both languages. Wire login, screen behavior, quiet detection, menu bar preferences, and helper removal. Localize the menu and CLI from the same policy outcomes.

**Done when** §4.7 passes on a clean install for the available features. Verify that everyday settings take effect and survive restart. With quiet detection on, a download keeps an untimed session awake until the configured ten-minute quiet period has elapsed.

### M7 — Add opt-in developer integrations

Finish scoped CLI installation, optional MCP, Claude Code and Codex skills, and automatic detection. Back up existing tool configuration and make install and uninstall idempotent. Show actual install and permission status in Automation and AI agents.

**Done when** a fresh install has integrations disabled, the user can turn on each one independently, and repeated setup or cleanup preserves unrelated agent configuration. The MCP calls observe the same reason, permission, and time rules as the CLI.

### M8 — Add system surfaces and verify performance

Ship App Intents, small and medium widgets, and the three macOS 26 Control Center controls. Route every action to the same engine. Check the menu bar glyph at its actual size, the countdown across state transitions, and suspension of the drip when it is hidden or Reduce Motion is on. [Apple's WidgetKit controls guide](https://developer.apple.com/documentation/widgetkit/creating-controls-to-perform-actions-across-the-system)

**Done when** the main menu, CLI, intents, and widgets agree on session state. Record idle and active CPU, idle memory, packaged size, and CLI and hook latency against §12.

### M9 — Package and release

Finalize app, helper, and update identities. Sign, notarize, and staple the DMG. Publish the Sparkle appcast and Homebrew cask after install, upgrade, and removal checks.

**Done when** the signed DMG and cask install on a clean Mac, a signed update works, removal restores the helper's power changes, and release notes list verified lid-closed configurations. Include a first-use walkthrough, CLI examples, and guidance for blocked lid-closed use.

## 17. Out of scope

Trigger rule engine, gaming and streaming tools, keyboard cleaning, virtual or headless displays, mouse jiggling or "stay active", fan control, disk keep-alive, Wi-Fi tools, a Mac App Store build.

**v2** covers scheduled agent runs, a waiting-on-user state, keep awake while a chosen app runs, wake summaries, phone notifications, CPU temperature, and settings export. **v3** covers a Linux daemon and tray app, then Windows.

## 18. Verification still needed

| Resolve by | Check |
|---|---|
| M0 | Verify how Phin can read the immediate-password setting, how display sleep behaves under the lid, and when the approved daemon starts after reboot. [Lock Screen settings](https://support.apple.com/en-sg/guide/mac-help/mchlp2270/mac) · [SMAppService registration](https://developer.apple.com/documentation/servicemanagement/smappservice/register%28%29) |
| M0 and M4 | Confirm the `pmset` override and readback on each proposed hardware and macOS configuration. Verify battery-temperature units and availability. Build the supported configuration list from physical results. [Apple's pmset implementation](https://github.com/apple-oss-distributions/PowerManagement/blob/main/pmset/pmset.m) |
| M5 and M7 | Verify actual Claude Code event payloads and sandbox access. Determine the supported version range. Verify any additional Codex or Cursor hook before exposing its installer. |
| M6 | Validate quiet detection against a real download and render. Use the assertion, CPU, and network observations in §6.2. |
| M9 | Confirm release bundle IDs, Developer ID, final GitHub organization and tap, and support URLs before using them in release artifacts. |
| v2 and v3 | Verify schedule sources and wake behavior for v2. Verify permissions and platform APIs for Linux and Windows in v3. |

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
