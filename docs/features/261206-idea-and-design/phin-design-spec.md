# Phin v1 product spec and implementation plan

*Close the lid. Keep it brewing.*

| | |
|---|---|
| Status | **v1.1 · 12 Dec 2026 · implementation handoff, updated after the design review ([decision log](#20-decision-log))** |
| Idea | [Phin idea](phin-idea.md) |
| Design | [Interactive HTML preview](phin-design.html). The preview simulates power, permission, and safety states. Where it differs from this spec, the spec wins (§4.4). |
| Build order | [Implementation plan](#16-implementation-plan) |
| Current build | [Public beta, Claude Code first](../261212-claude-code-first/SPEC.md): spec and [plan](../261212-claude-code-first/PLAN.md) |
| Repo | `github.com/phin-app/phin` (org name to claim) |
| License | MIT |
| Platforms | macOS 14+ on Apple Silicon first (Liquid Glass on macOS 26+), then Linux, then Windows |

Phin is a macOS menu bar app that keeps the Mac awake for a download, render, presentation, or agent task. The first launch offers a one-hour session in one click. Apple Silicon MacBooks on a tested macOS version can stay awake with the lid closed after macOS approval and a one-minute self-test on that Mac.

The first release is aimed at people who run AI agents on MacBooks, starting with Claude Code. The menu stays simple for everyone.

The name comes from the *phin*, the Vietnamese drip coffee filter: slow drip, all-night awake.

Use this spec for native behavior and copy, the [HTML mockup](phin-design.html) for layout, and the [implementation plan](#16-implementation-plan) for delivery. The repository currently contains the design and documentation. Native power behavior still needs physical verification.

---

## 1. Principle #1: lightweight, for every user

Every feature, PR and dependency is checked against these rules. If a change breaks one, it does not ship.

1. **The menu stays small.** The menu shows the main action, duration, and whether the user can close the lid. Preferences live in Settings.
2. **Works on first run.** The default lid-open session starts before any setup or permission prompt. Ask for macOS admin approval when the user chooses lid-closed setup. Developer tool installation has its own opt-in.
3. **Resource budget.** Keep the app bundle under 10 MB, idle memory under 30 MB, and idle CPU near zero. React to power, heat, lid, display, sleep, and process-exit events. Use one timer for the next engine deadline. While active, update the menu bar countdown at minute boundaries and sample battery temperature every 60 seconds when macOS reports it. Renew a helper grant only while Phin needs a power override. Pause the brewing animation when the menu bar is hidden (§6.8).
4. **Opt-in** for anything that needs extra permission or touches other apps: lid-closed mode, adding hooks to agent tools, and in later versions the MCP server, agent skills, and scheduled agent runs.
5. **Not doing:** gaming tools, keyboard cleaning lock, virtual displays, mouse jiggling, fan control.

## 2. Who it is for

- **AI agent user (launch audience).** Runs Claude Code, Codex and similar, often several at once. Wants the Mac awake exactly while agents work, with the lid open or closed, and asleep again when they finish or stall waiting for permission.
- **Everyday user.** Wants the download, render, export or video to keep going with the lid closed. Never opens Settings. Reads plain words, not "assertions" or "sessions".
- **Developer / automation.** Uses the same menu. Settings > Automation opens developer tools directly, with CLI installation and agent hooks. Settings > AI agents controls access and time limits for agents and for other apps and scripts.

## 3. Competitive context (Dec 2026)

Many keep-awake tools exist: Amphetamine (closed source, App Store), Keepresso, Adrafinil (agent-focused, macOS 26.4+), Double Shot and NoNap. Lid-open keep-awake alone is a commodity: `caffeinate`, KeepingYouAwake and Amphetamine are free, and agent hosts such as Orca already run `caffeinate` while they work. Lid-closed mode with safety and agent awareness is Phin's reason to exist, which is why M0 decides go or no-go (§16).

The one to measure Phin against is **Keepresso**: a native Swift app under GPL-3.0 for macOS 14+. Its GitHub page in October 2026 listed:
- lid-closed mode and battery, heat and time stops;
- a large trigger engine;
- for agents: leases with heartbeats, a CLI, an MCP server and an agent skill; detection of Claude Code, Cursor, Codex, Grok and Antigravity; scheduled AI runs;
- a menu bar countdown and 15 languages without Vietnamese;
- extras such as gaming tools and a virtual display.

Where Phin stands:

- **Simplest** of the agent-aware tools (rule 1): no rule engine, no extra tools.
- **The user is in charge of agents:** a reason for every agent request, approval the first time (installing an agent's hooks counts), per-agent limits, never past the user's limits.
- **No heartbeats:** every agent and script session is bound to a process or has a deadline (§5).
- **Safer defaults with the lid closed:** separate, stricter limits; Phin locks the Mac itself; Low Power Mode before stopping; 60 s warning; no keeping the Mac awake for an agent that is stuck waiting for you.
- **Vietnamese and English** at 1.0.
- **Cross-platform core** in Rust, with native UI per platform.
- **MIT.** Learn ideas from GPL projects; never copy their code.

## 4. Product surface

The mockup shows the primary screens. Localize the native app in English and Vietnamese. Use the same menu and Settings window for everyone.

### 4.1 Screens

| Surface | What it does |
|---|---|
| Menu bar icon | Template glyph drawn from the app icon (Appendix A). Off: empty glass, nothing else. During a session the glass fills drop by drop and a pill beside it counts down, e.g. `[glass] 00:59`, or shows `∞` (§6.8). |
| Menu — off | **Keep awake for 1 hour**, with a duration picker, access to lid-closed setup when available, and one **Settings…** entry. Shows the reason for the last stop, and "Agents paused until your Mac sleeps" with **Resume** after a stop-all. |
| Menu — awake | Time remaining (or the latest stop time), confirmed lid status, **+30 min**, and **Stop keeping awake**. Up to three agent rows with the agent, project or reason, state, and a stop action, then "Show all ({n})". |
| Lid-closed setup | Contextual macOS approval when the user chooses **Set up…**, then the one-minute self-test on this Mac (§6.4). |
| Agent asks | Who is asking, the reason or command, requested time, and the mode Phin can grant. **Allow this time**, **Always allow** (the agent, or "apps and scripts"), or **Don't allow**. |
| First launch | A hint about where to find Phin and a **Keep awake for 1 hour** button. |
| All settings | Tabs: Safety, AI agents, Automation, General, About (§4.2). About has version, updates, "Support Phin" (Sponsor on GitHub, Buy me a coffee), links (source, report a problem, what's new, MIT License), and **Remove Phin…**. |
| App icon | A phin on a glass of cà phê sữa: five flat shapes, three colors, in Default, Dark, Clear and Tinted looks (Appendix A). Build it in Icon Composer from flat layers; macOS 26 adds the glass shine. |
| Control Center & widgets | 1.1 (§4.6, §8.5). |

### 4.2 Settings: what each control does

| Control | Where | Default | Meaning |
|---|---|---|---|
| Keep awake with the lid closed | Safety | on, once approved and self-tested | Allows lid-closed use once the helper is approved, this Mac has passed the self-test on its macOS version, and current conditions permit it (§6.4). One global setting; there is no per-session switch. |
| Turn off the screen and lock | Safety | on | When the lid closes, Phin locks the Mac and confirms the lock. If it can't confirm, it releases lid-closed mode and the Mac sleeps. Where self-lock is unavailable, lid-closed use requires macOS to ask for a password immediately (§6.4). Off: your macOS Lock Screen settings apply as usual. |
| Allow lid-closed use only while plugged in | Safety | off | Lid-closed mode works only on power (§6.4). |
| Stop at battery level (lid open) | Safety | 20% | 10–50% in 5% steps. |
| Stop at battery level (lid closed) | Safety | 30% | 20%, 30%, 40%, or 50%. |
| Stop when my Mac gets (lid open) | Safety | Hot | Warm, Hot, or Very hot. |
| Stop when my Mac gets (lid closed) | Safety | Warm | Warm or Hot. |
| Stop if battery temperature exceeds | Safety | 45 °C | 40, 45, or 50 °C. Applies when macOS reports battery temperature (§6.3). |
| Stay awake for at most | Safety | 12 hours | 4 / 8 / 12 / 24 hours, or No limit (applies only while on power). |
| Lid closed on battery, at most | Safety | 4 hours | 1 / 2 / 4 hours. Counts only time spent with the lid closed on battery. |
| Use Low Power Mode on battery | Safety | on | With the lid closed on battery, turn Low Power Mode on; afterwards, turn it back off unless the user changed it during the session. |
| Allow agent requests | AI agents | on | Turning this off denies every request from agents and from other apps and scripts with exit 3. |
| Permission and time limit, per agent | AI agents | Ask me first · 8 hours | Ask me first, Always allow, or Never. Time limits are 1, 2, 4, 8, or 12 hours. A row appears the first time an agent asks. Installing an agent's hooks adds its row set to Always allow (§8). |
| Other apps and scripts | AI agents | Ask me first · 8 hours | The same choices for callers that aren't a recognized agent: Terminal, scripts, cron (§6.5). |
| Let agents use lid-closed mode | AI agents | on | Agents still follow the user's battery, heat and time limits. |
| Command-line tool | Automation | — | Shows where `phin` is installed; install button for DMG installs (§9). |
| Claude Code hooks | Automation | off | Add or remove hooks explicitly (§8.1). Adding them sets Claude Code to Always allow. |
| Codex hooks | Automation | off | Added in M7 through the agent harness (§8.2). Adding them sets Codex to Always allow. |
| Open Phin when I log in | General | on | `SMAppService.mainApp`. |
| Language | General | macOS language | English or Tiếng Việt; English if neither. |
| When a session ends | General | Sleep as usual | Choose what happens when the last session finishes: sleep as usual, lock the screen, or sleep now. |
| Show time left in the menu bar | General | on | The countdown pill (§6.8). Off: only the glass fills. |
| Animate the coffee drip | General | on | A drop falls every 3 s in the menu bar while brewing (§6.8). Off: the drop stays still. |
| Keep the screen on | General | on | While the lid is open, sessions you start from the app keep the display on too. Agent and script sessions never do. Closing the lid turns the built-in display off regardless. |
| Install updates automatically | About | on | Sparkle. |

Not in 1.0: "Notice agents automatically" and "Stop untimed sessions when my Mac goes quiet" (cut, §17); "Show battery temperature", "MCP server" and "Phin skill for agents" (1.1).

Heat words map to `ProcessInfo.thermalState`. Cool is `nominal`, Warm is `fair`, Hot is `serious`, and Very hot is `critical`.

### 4.3 First use

Open the menu on first launch with a short hint about where to find Phin again. A user can start with the default hour and no configuration. Request macOS approval in the lid-closed setup flow when the user chooses **Set up…**, followed by the self-test. Ask for notification permission during lid-closed setup or hook installation, whichever comes first, never at first launch. Users can dismiss the menu and open it again from the menu bar.

### 4.4 Using the preview

- This spec owns behavior and copy. The mockup shows layout. Where they differ, follow the spec and update the mockup to match.
- The HTML simulates lid approval and power changes. Its **Preview condition** selector belongs to the preview, outside the app's menus.
- The temperature setting uses the battery temperature in v1, when macOS reports it. CPU temperature is a v2 feature.
- The mockup's Control Center and widget boards are 1.1 work. The canvas draws Control Center as a single group; build the three controls individually.

### 4.5 Visual language

Build natively in SwiftUI with system components. The HTML uses browser type and translucency to preview SF Pro and Liquid Glass.

| Token | Value | Use |
|---|---|---|
| Accent | `#6F4E37` coffee brown | primary buttons and switches that are on |
| Accent text on dark | `#D4B08C` | accent-colored text in dark mode (keeps 4.5:1) |
| Link | `#5A3E2B` (hover `#3F2B1E`) | text links in light mode |
| Text | `#1C1917` / `#44403C` / `#57534E` | primary / secondary / tertiary on light glass. In dark mode use the system label colors. |
| Warning | system orange | the countdown pill and inline message during a safety warning or while an agent waits for you |
| Font | SF Pro (system), monospaced digits for times and percentages | window title 18 pt semibold · awake title 21 pt · welcome and About title 25 pt · body 14–15 pt · secondary 13 pt · menu bar pill 12 pt |
| Radius | everyday popovers 24 pt · primary controls 13 pt | |
| Spacing | 18 pt panel padding, 14 pt between groups | |
| Targets | ≥ 44 pt for anything clickable | |

- **Glass.** Use system Liquid Glass where the deployment target supports it, with a SwiftUI material fallback on earlier macOS versions. Popovers and Settings share the translucent treatment. The wallpaper and 62% tint illustrate the effect in the mockup. Verify legibility in light and dark appearance and with Reduce Transparency enabled.
- **Icons.** SF Symbols for UI glyphs, and the Phin glyph (Appendix A) for the brand.
- **Motion.** Only the menu bar drip (§6.8). Follow Reduce Motion everywhere.
- **Words.** Use "Keep awake", "Stop keeping awake", "Keep the lid open", and "You can close the lid".

### 4.6 Screen by screen

Exact copy is in quotes. `{…}` marks text that changes.

**Menu — off** (popover, 380 pt wide)

- Header with the Phin icon, "Phin", and "Settings…".
- Primary button "Keep awake for 1 hour". The disclosure beside it offers "30 minutes", "1 hour", "2 hours", and "No timer". The button reflects the selected duration. For "No timer", show "Phin still follows your safety limits."
- "Keep awake with the lid closed" shows whether setup is available or a condition prevents it. Show "Set up…" when approval or the self-test is needed.
- After a stop, show the reason near the start button: a safety reason, or "Stopped: your Mac went to sleep" after a real sleep (§6.3). Disable starting if the current safety checks would prevent it.
- After "Stop keeping awake", show "Agents paused until your Mac sleeps" with "Resume" (§5).

**Menu — awake**

- "Your Mac is awake" and "{time left}" appear after macOS confirms the applied power effect. When any session has no end time of its own, show "Stops by {time} at the latest" instead of the time left, or "Until you stop it" when no limit applies (§6.8). Keep the countdown and lid status close together. Use a green lid icon with the text "You can close the lid" for verified readiness.
- Show "You can close the lid" only while lid-closed use is verified for the current session. Otherwise show "Keep the lid open" with the reason and a relevant action when available. Recheck when power, permission, or safety conditions change.
- Show "+30 min" for a timed session the user started. "Stop keeping awake" ends every session, skips the grace period, allows normal sleep, and pauses automatic requests until the Mac sleeps or the user resumes (§5).
- Agent rows: up to three, most recent first, then "Show all ({n})". Each row shows the agent, the project label "{repo} · {worktree}" for hook sessions or the agent's reason word for word, its state, and "Stop {agent}". Stopping a row ends only that session and skips grace.
- While an agent waits for the user, its row shows "Waiting for you" (§6.5). When the end of that wait is the time the pill shows, the pill counts it down in orange (§6.8).
- During a safety warning, show the reason, remaining time, and next action when one applies. For example, "Phin will stop in 1 minute. Battery is low. Plug in to keep going."
- During the grace period, show "Normal sleep resumes in {time left}."

**Lid-closed setup**

- "Keep awake with the lid closed" explains that macOS needs approval once and that Phin then checks that it works on this Mac.
- "Continue to approval" opens the macOS approval flow. "Not now" returns to the previous view. Any current lid-open session can continue.
- Self-test: "Close the lid, wait about 30 seconds, then open it." On success, show "Lid-closed mode works on this Mac." and "You can close the lid". On failure, show "Keep the lid open" with what failed, and "Share result".
- "Share result" opens a prefilled GitHub issue with the Mac model, chip, macOS build, and the result. Nothing is sent unless the user submits it.
- On a macOS version this release hasn't been tested on, show "Lid-closed mode isn't available on macOS {version} yet." and keep lid-open use available.
- Show "Keep the lid open" while checking or when approval or the self-test fails. Only where self-lock is unavailable: if Lock Screen settings block lid-closed use, explain the immediate-password requirement and offer to open those settings.

**Agent asks** (panel under the menu bar icon, plus a notification with the same buttons)

- Name the agent, show "Keep your Mac awake for {duration}?", and quote the reason word for word.
- For other apps and scripts, show the app the request came from where the agent's name would go: the nearest app in the process ancestry, such as "Terminal" or "iTerm2", or the process name, such as "cron". Quote the reason. Without one, show the wrapped command for `phin run`; a `phin on` without a reason shows only the app (§6.5).
- Show the mode Phin can grant and the battery limit that applies to that mode. An explicit lid-closed request requires that mode to be available; otherwise the caller gets exit 5.
- Buttons:
  - **"Allow this time"** (primary): this session only.
  - "Always allow {Codex}": sets the recognized agent to Always allow. Only show this choice when Phin recognizes the agent from verified process ancestry. For other apps and scripts, show "Always allow apps and scripts".
  - "Don't allow": the caller gets exit 3.
  - Pending requests expire according to the caller's approval window (§7).

**First launch** (popover, 380 pt wide)

- App icon, "Welcome to Phin", and "Find Phin in your Mac's menu bar whenever you want to keep it awake."
- "Keep awake for 1 hour" starts the default session and shows the awake menu.

**All settings** (window, about 760 pt wide and up to 720 pt tall). The title shares a header with five pill-shaped tabs in this order: "Safety", "AI agents", "Automation", "General", "About". Safety opens first. The selected tab uses a light pill and follows keyboard focus. The window fits the selected tab, with the header kept visible when content scrolls. Controls and defaults are in §4.2.
- **Safety:**
  - "Lid closed" shows current readiness (approval, tested macOS version, self-test) and offers "Set up…" when needed. It contains the lid-closed, screen-lock, charger-only, and Low Power Mode settings.
  - Expand "Safety limits" to see the lid-open and lid-closed battery, time, and heat limits together with the battery-temperature limit.
- **AI agents:**
  - "Other apps and scripts" comes first, then a row for each agent that has asked or whose hooks are installed. Each row has a permission choice and a time limit. Permission choices are "Ask me first", "Always allow", and "Never".
  - "Agent requests" groups the shared settings.
    - "Allow agent requests".
    - "Let agents use lid-closed mode": "They still follow your battery, heat and time limits."
- **Automation:**
  - "Developer tools": "Command-line tool" shows "Use phin from Terminal." and "Install CLI" for a DMG install. Once installed, show the executable path.
  - "Agent integrations" shows the Claude Code hooks (and the Codex hooks from M7), each with its current setup status. For Codex, show "Trust Phin's hooks once in Codex: run /hooks." "Manage agent permissions" opens the AI agents tab.
- **General** groups login, language, end behavior, and the screen setting under "App behavior". "Menu bar" groups the countdown and drip settings.
- **About:**
  - App icon (80 pt), "Phin", "Version {1.0.0 (100)}", "Close the lid. Keep it brewing."
  - "Updates": "Check for updates" (then "Phin {1.1.0} is ready" with "Install and restart") and "Install updates automatically".
  - "Support Phin" offers "Sponsor on GitHub" and "Buy me a coffee".
  - Links: "Source code" · "Report a problem" · "What's new" · "MIT License".
  - "Remove Phin…" asks for confirmation and explains that it restores the original sleep settings, removes Phin's hooks from agent tools, and unregisters the helper (§6.4, §8.1).

**Control Center and widgets** (1.1; macOS 26 controls, widgets on macOS 14+)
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
| Lid approval deferred, refused, or unavailable | A safe lid-open session can continue, including on an untested macOS version or after a failed self-test. The menu says "Keep the lid open" and offers a relevant next action when available. |
| Self-test | On a tested macOS version, the user completes the self-test in about a minute. Pass and fail both explain the result, and fail offers "Share result". |
| Lid-closed readiness changes | Both the awake menu and the Safety tab reflect the current result. The menu shows "You can close the lid" only after the helper confirms the active override on a Mac that has passed the self-test. |
| Safety warning | The menu gives the reason, remaining time, and recovery action when there is one. After a stop, the reason appears on the idle menu. |
| Agent waits for you | A Claude Code permission prompt shows "Waiting for you"; after 10 minutes without activity, the session ends with a notification and the Mac can sleep. |
| Stop keeping awake | After "Stop keeping awake", a new Claude Code prompt doesn't start keeping the Mac awake again until the Mac has slept or the user chooses "Resume". |
| Developer tools | From Settings, Automation is one tab selection away. A clean install leaves every agent hook off until explicitly enabled. |
| Keyboard and accessibility | Keyboard users can start, stop, select duration, and navigate Settings. VoiceOver announces lid status and safety changes. The layout fits both English and Vietnamese at the intended sizes. |

## 5. Concepts

- **Session.** A request to stay awake with an owner, deadline when applicable, and requested lid mode. The engine tracks the mode macOS actually applied.
- **Owner.** `user` for a direct app action. `agent` for a recognized agent process. `cli` for any other caller, governed by the "Other apps and scripts" row.
- **Binding.** Every session started by an agent, app, or script is bound to a verified process or has a deadline; there are no heartbeats or leases. A recognized agent's session ends with its process. `phin run` binds to its child command. Other `phin on` requests get a finite deadline (one hour by default). Sessions the user starts in the app last for the chosen duration, or until stopped with "No timer", within the safety limits.
- **Turn session.** A session started by an agent hook for one prompt or turn, keyed by the agent's verified process, its session ID, and its prompt or turn ID (§8).
- **Awake period.** Starts when Phin first applies a power effect and continues across overlapping sessions, refreshes, and grace. A real sleep ends it. Global time limits apply to the whole period.
- **Policy.** The user's safety limits plus per-agent permission and limits. Agents can never go past them.
- **End action.** What happens when the last session ends: `sleep_as_usual` (default), `lock_screen` or `sleep_now`.
- **Grace period.** After the last session ends on its own (a timer, an agent finishing), hold the previously confirmed power effect for up to three minutes while it remains eligible and within budget. Skip grace for `sleep_now`, safety stops, and any stop the user clicks in the app.
- **Pause.** After "Stop keeping awake", automatic requests (hooks, agents, other apps and scripts) are not granted until macOS reports an actual sleep, or the user starts a session or chooses "Resume" in the app.

## 6. Behavior

### 6.1 Session lifecycle

| State | Transition |
|---|---|
| Pending | Approval is required. A valid approval moves the request to Applying. Denial, expiration, or loss of the required caller ends it. |
| Applying | Recheck policy and safety, then ask the platform to apply the requested mode. After acknowledgement, publish Active with the effective mode. An inherited lid preference may fall back to a confirmed lid-open session. |
| Active | The OS has confirmed the power effect. Reevaluate on platform events, deadline, policy changes, and owner exit. An agent turn session can be waiting for the user (§6.5). |
| Warning | A configured safety stop is imminent. Keep the reason and deadline visible in the menu and CLI, with an optional notification. Return to Active if the condition clears in time. |
| Ended | Release unused power effects. If the last session ended on its own, apply the selected end action and any applicable grace. Record the reason in the local log. |

- A stopped request stays stopped when the same ID refreshes. A new prompt or turn may request a new session under the same policy (§8), except while automatic requests are paused.
- A new prompt in the same agent session ends that session's earlier turn sessions. Turns run one at a time, so this covers a missed stop or interrupt event.
- Keep requested mode, effective mode, and any blocker distinct in the engine snapshot. The menu and CLI read that snapshot. Only a confirmed override can produce "You can close the lid".
- Serialize platform events and commands through the engine. If a stop or safety change invalidates a pending platform action, ignore its stale result and release any power effect it acquired.

### 6.2 Stop conditions

| Condition | Applies to | Default |
|---|---|---|
| Time up | sessions with an end time | menu duration, `--for`, `--until` |
| Stopped | any | menu stop actions, `phin off` |
| Owner exited | bound sessions | immediately (process-exit event) |
| Turn ended | agent turn sessions | the agent's stop or interrupt event; held while background tasks remain (§8.1) |
| Superseded | agent turn sessions | a new prompt in the same agent session |
| Waiting for you | agent turn sessions | 10 minutes on a permission prompt with no activity (§6.5) |
| Mac slept | your sessions | a real sleep (§6.3) |
| Safety limits | all | §6.3 |

### 6.3 Safety limits (user-editable; agents cannot exceed them)

| Rule | Lid open | Lid closed |
|---|---|---|
| Battery floor (on battery) | 20% | 30% |
| Heat (thermal state) | Hot (`serious`) | Warm (`fair`) |
| Battery temperature, when reported | over 45 °C | over 45 °C |
| Max time | 12 hours | 4 hours on battery, 12 hours on power |
| Low Power Mode | unchanged | on while on battery; turned back off after, unless you changed it |

- The battery floor applies at or below the chosen percentage. A running session gets a 60-second warning. At start, reject a mode if a safety limit already prevents it. When evaluating lid-closed readiness, use the limits that will apply after closing.
- A heat state at or above the selected threshold, or a reported battery temperature above its threshold, must persist for three minutes. For a heat warning, try Low Power Mode once when the confirmed helper can apply it and the mode is off. Recheck after three minutes. If the limit still applies, stop after the warning. With the helper unavailable, proceed directly to the warning.
- Battery temperature is optional. Read it from both known IORegistry locations (§10). A missing value never blocks or releases lid-closed mode; macOS thermal state is the required heat signal.
- Count the general time limit across the whole awake period, including grace. On power, use the chosen general maximum or no general maximum. On battery, a no-limit setting uses the 12-hour default. Count actual lid-closed time on battery cumulatively within the same period. Opening the lid or plugging in pauses that counter. The closed-on-battery cap further constrains the general cap.
- Apply the earliest relevant session, agent, or global deadline. Warn 60 seconds before a known global cap without extending it. Refreshes, overlapping sessions, and "+30 min" share the same budget. When a global cap ends the period, automatic requests wait until macOS reports an actual sleep or the user starts a new period from the app. All current safety checks still apply.
- Measure deadlines with a clock that keeps counting during sleep (`mach_continuous_time`). Rust's standard `Instant` stops during sleep on macOS, so don't use it for deadlines. Use local wall time to interpret `--until` and for display. Preserve the original deadlines across app restarts in the same boot.
- **Real sleep.** When macOS reports an actual sleep (Apple menu > Sleep, the lid closing without lid-closed readiness, low battery, or a thermal emergency), the awake period ends. On wake, end the user's own sessions and show "Stopped: your Mac went to sleep" with an option to start again. Agent sessions continue if their process is still alive and they're within their limits. The time limits count from zero in the new period.
- Release the lid-closed override immediately if an applicable lid, power, battery-level, or thermal reading becomes unavailable, or if the helper loses authority. Show which check failed. Continue with a confirmed lid-open session only if the original request allowed it and current safety checks pass.

### 6.4 Lid-closed mode (macOS)

1. **Check eligibility.** Require an Apple Silicon MacBook; a macOS major version marked as tested in this Phin release, meaning the M0 checklist has passed on it (§15; macOS 27 at launch, Q24 in §20); a passed self-test on this Mac for that major version; an approved helper; the active desktop account; and valid required readings (lid, power source, battery level, thermal state).
2. **Run the self-test** once per Mac per macOS major version. After approval, Phin applies the override and asks the user to close the lid for about 30 seconds, then reopen it. The test passes when the Mac never slept (no sleep notification, and the continuous and absolute clocks advanced together), the screen was locked at reopen, and the release restored the original values on readback. The test always checks the lock, whatever the **Turn off the screen and lock** setting, so the result stays valid if the setting changes. It runs on the current power source; if M0 shows that battery behaves differently, it asks the user to unplug for a minute. Results stay on the Mac. "Share result" opens a prefilled GitHub issue that the user can submit.
3. **Recheck after macOS updates.** After a minor update, run a silent check before the next lid-closed session: the helper applies the setting, reads it back, restores it, and reads it back again. After a major update, lid-closed mode stays off until a Phin release marks that version tested; then the self-test runs again.
4. **Apply the override.** The signed app requests a short grant from the helper. The helper records the original `disablesleep` and Low Power Mode settings in an atomic, root-owned journal before changing them. It verifies the new setting after every write. Renew only while an eligible session needs an override and the relevant facts remain valid.
5. **Lock when the lid closes.** With **Turn off the screen and lock** on, the app locks the session on the clamshell-close event and confirms the lock within a few seconds. If it can't confirm, release the override and request sleep. On a macOS version where the self-lock call fails M0, fall back to requiring the immediate-password setting: read it with `sysadminctl -screenLock status`, which works without admin rights, and offer Lock Screen settings when action is needed.
6. **Handle the lid.** With no external display, closing the lid turns off the built-in display. When an external display is connected, defer to macOS clamshell behavior and release Phin's lid override. With charger-only mode active, losing power while closed restores normal sleep before requesting sleep. When the last session ends with the lid closed and no external display, restore the original values and then request sleep, whatever the end action.
7. **Restore the settings.** Release when the last eligible session and its grace end, or immediately on app disconnect, expired grant, logout, or fast user switching. A screen lock belonging to the same desktop user can continue. Launch the approved daemon at boot and on helper relaunch to recover any unfinished restoration before accepting another grant. Restore the saved values and confirm readback before clearing the journal. Restore Low Power Mode only if its current value is still the one Phin set. Apply the same restoration sequence before unregistering the helper during "Remove Phin…".

The app crash and hang acceptance target is verified restoration within 10 seconds of losing the app or its renewals. Gate lid-closed support on the [hardware checklist](#m0--prove-lid-closed-operation), including a reboot with a pending journal, and on the per-Mac self-test. When the helper cannot confirm a write or restoration, surface the failure in status and leave the journal available for recovery.

### 6.5 Agents

- **How Phin learns an agent is working**, best first:
  1. Verified hooks. Claude Code in the beta; Codex in 1.0 through the agent harness (§8.2); other agents in later versions through the same harness, after verifying each tool's events.
  2. The agent or a script calls `phin` itself. In 1.1, the MCP server and the agent skill add explicit agent requests (§8.3, §8.4).
- **Who is calling.** Derive the peer UID and PID from the socket. Walk up to 16 parent processes to recognize a known agent: `claude`, `codex`, `cursor-agent`, `grok`, `gemini`, `opencode`, `aider`, `amp`, `copilot`. Bind a recognized agent to its verified PID and process start identity so PID reuse cannot inherit a request. A supplied `PHIN_AGENT` label can help describe a request. Saved approval for a specific agent requires recognized ancestry. A hook handler acts only when the verified host is the agent it was installed for (§8.1).
- **Permissions.** Recognized agents use their own Always allow, Ask me first, or Never setting. The default is Ask me first with an eight-hour limit. Installing an agent's hooks sets it to Always allow. Callers that aren't a recognized agent share the "Other apps and scripts" row, with the same choices and defaults; its panel offers "Always allow apps and scripts". "Allow agent requests" off denies every row. Users can change limits and the shared permission for agents to use lid-closed mode.
- **Rows.** The AI agents tab starts with "Other apps and scripts". A row appears for an agent the first time it asks or when its hooks are installed.
- **Reason.** Recognized agents must give a nonempty reason. Other apps and scripts may omit it; Phin then shows the command for `phin run`, or the calling app's name for `phin on`. Direct controls in the app start without one. Hooks derive the label from the project: the repo name, plus the worktree name when they differ (for example "phin · Implement-plan").
- **Waiting for you.** When an agent's hook reports that it is waiting for permission, its turn session gets 10 more minutes. Tool activity or a new prompt clears the wait. If the time runs out, the session ends with `waiting_for_you`, Phin sends a notification, and the Mac can sleep. A later tool event or prompt can start a new session.
- Scope start IDs and stop to the requesting owner. Recognized agents use their verified process identity. For other CLI callers, use the verified invoking process as the scope so subsequent commands from the same shell can manage that session. The deadline still applies after the original `phin on` process exits. Only direct app controls can stop all owners or approve a request. Agent policy governs Phin requests from cooperative processes running under the current account.

### 6.6 Scheduled agent runs (v2, Beta, opt-in)

Read names and times from opted-in local agent schedules. Wake the Mac a few minutes early, keep it awake until the run ends, and apply the end action. Verify the schedule source and wake behavior in v2 (§18).

### 6.7 Notifications

Kept to a minimum, each one optional:

- a safety stop is coming in 60 s (with the reason);
- a session was ended by a safety rule;
- an agent asks for permission (with Allow this time / Always allow / Don't allow actions);
- an agent waited 10 minutes for you, so Phin let the Mac sleep;
- an update is available (Sparkle, About tab).

Ask for notification permission during lid-closed setup or hook installation, whichever comes first, never at first launch.

### 6.8 Menu bar countdown

The menu bar item answers "how long until my Mac can sleep?" at a glance: the glass brews, the pill counts down.

| State | Glass | Drop | Pill |
|---|---|---|---|
| Off | empty | none | none |
| Every session has its own end time | fills in 5 steps: empty for the first 20% of the session, then 1/5, 2/5, 3/5, 4/5 | falls while the glass is empty to 3/5; gone at 4/5 | time left, `HH:MM` |
| Last session ended (grace period) | full | none | `00:03` → `00:01`, then off |
| Some session has no end time of its own ("No timer", an agent working) | 3/5, steady | falls | `∞` |
| An agent is waiting for you, and its wait ends last | as before | as before | turns orange and counts down the rest of the 10 minutes |
| Safety stop coming (60 s warning) | as before | as before | turns orange and shows the time to the stop |

The drop is what tells "brewing" from "off" when the pill is hidden: an empty glass with a drop has just started; an empty glass without one is off.

- The pill counts down only when every active session has its own end time, using the latest of those, capped by active limits. A waiting agent session counts, with the end of its wait as its end time. Otherwise the pill shows `∞`, and the menu shows "Stops by {time} at the latest": the latest time any session could still run under its own and the global limits. When a session has no limit at all ("No timer" on power with No limit), the menu shows "Until you stop it".
- The pill shows hours and minutes, rounded up (never `00:00` while running), and changes once a minute. No seconds.
- **Drip animation.** Every 3 s a drop forms under the phin (about 0.9 s), hangs for a moment, falls to the coffee (about 0.7 s) and disappears into it. The rest of the cycle is still. Draw it as a short frame sequence at about 12 fps and stay idle between drips.
- The drip pauses, with the drop resting under the phin, when the display is asleep or the lid is closed, the screen is locked, Reduce Motion or Low Power Mode is on, or Drip animation is off.
- "+30 min" recalculates the level, so the glass can drop back a step.
- Pill: monospaced digits, 12 pt semibold, a light system fill behind it, system orange during a warning or while it counts down an agent's wait. Highlighted with the rest of the item when the menu is open.
- VoiceOver reads the item as "Phin, 1 hour 12 minutes left", "Phin, awake, stops by {time} at the latest", or "Phin, awake until you stop it".

## 7. CLI (`phin`)

One Rust binary. It is also the hook handler.

```
phin on      [--for 2h | --until 07:00] [--reason TEXT] [--lid | --no-lid]
             [--id NAME] [--pid PID] [--wait SECONDS] [--json]
phin off     [ID | --all] [--json]
phin run     [--for 2h] [--reason TEXT] [--lid | --no-lid] -- CMD [ARGS...]
phin status  [--json] [--watch]
phin hook    claude-code | codex             # reads event metadata on stdin
phin hooks   install | uninstall claude-code | codex
phin doctor                                   # checks app, helper, socket, hooks, settings
phin version
```

`phin mcp` (the MCP server over stdio) arrives in 1.1 (§8.3). `codex` hook modes arrive in M7.

- **Durations:** `90s`, `30m`, `2h`, `1h30m`. `--until HH:MM` means the next time it is that local time.
- **Caller and reason.** A start from a recognized agent requires `--reason`; a missing or blank reason returns exit 2. Other apps and scripts may omit it. `--pid` can bind a request to a verified process owned by the same UID while retaining the original caller's permissions. Repeating an owned `--id` refreshes within the original limits.
- **Recognized agent approval.** For Ask me first, `on` waits up to `--wait` seconds (default 30) or until the request expires. If still pending, exit 4. A later approval can start the request within five minutes of submission while the same verified process is alive.
- **Other apps and scripts.** Follow the "Other apps and scripts" row. With Ask me first, offer Allow this time, Always allow apps and scripts, or Don't allow. The request expires when the CLI disconnects or its wait ends. On approval, `phin on` gets the requested duration, or one hour without `--for`; `phin run` lasts until its command exits, or for `--for` when given. Both stay within the row's time limit and the safety limits. Exit 4 at the wait deadline with a message that the request has expired.
- **Lid mode.** `--no-lid` requests lid-open operation. `--lid` succeeds only if the closed-lid override can be applied. An unavailable explicit request returns exit 5. With an inherited preference, return the confirmed lid-open result and the reason to keep the lid open.
- **Sandboxes.** Commands an agent runs inside its sandbox usually can't reach Phin's socket: Claude Code and Codex block Unix sockets by default. Phin writes no sandbox exceptions in 1.0. From inside a sandbox, `phin on` exits 5 with "Phin can't be reached from this sandbox".
- **`phin run`** always runs the command and returns its exit code. If Phin is unavailable or the request is denied, print one warning to stderr. Release the wrapped command's session when the child exits.
- **`phin off`.** Applies to sessions owned by the caller. `--all` stops all of that caller's sessions.
- **App startup.** Interactive CLI commands can start the app in the background and wait for its socket for up to five seconds. Hooks use the existing socket with a short deadline and do nothing if the app isn't running (§8.1).

### 7.1 Exit codes

| Code | Meaning |
|---|---|
| 0 | OK |
| 1 | Error |
| 2 | Usage error (bad flag, missing reason from an agent) |
| 3 | Denied (set to Never, user said no, agent requests off, stopped by you, or requests paused) |
| 4 | Approval wait elapsed. The response states whether the request is still pending or expired. |
| 5 | Requested power mode or Phin is unavailable, including from inside an agent's sandbox. |

### 7.2 JSON

`phin on --for 6h --reason "run test suite" --json` from an agent, lid closed on battery:

```json
{ "session_id": "claude-7f3a", "state": "active",
  "owner": { "kind": "agent", "name": "Claude Code", "pid": 4242 },
  "reason": "run test suite", "bound_to": "process",
  "ends_at": "2026-12-06T13:00:00+07:00", "lid_closed": true,
  "capped": { "reason": "max_time", "detail": "lid closed on battery: at most 4 hours" } }
```

`capped` is `null` when the requested duration was granted. `bound_to` is `process`, or `null` for a direct user session or a CLI session with a deadline. `owner.kind` is `user`, `agent`, or `cli`. `lid_closed` reports the applied ability to keep the Mac awake with the lid closed. When an inherited preference falls back, return `lid_closed: false` with a `lid_blocker` reason and detail.

`phin status --json`:

```json
{ "awake": true, "lid": "closed", "lid_closed": true, "lid_blocker": null, "external_display": false,
  "agents_paused": false,
  "power": { "source": "battery", "percent": 64, "battery_temp_c": 31.4, "low_power_mode": true },
  "thermal": "nominal",
  "sessions": [
    { "session_id": "user-1", "owner": { "kind": "user" }, "ends_at": "2026-12-06T08:24:00+07:00" },
    { "session_id": "claude-7f3a", "owner": { "kind": "agent", "name": "Claude Code" },
      "reason": "phin · Implement-plan", "state": "active" } ],
  "stopping": { "in_s": 60, "reason": "battery_floor", "detail": "battery at 30%, your limit with the lid closed" },
  "last_stop": { "at": "2026-12-06T02:10:00+07:00", "reason": "heat", "detail": "warm for 3 minutes with the lid closed" } }
```

`stopping` and `last_stop` are `null` when there is nothing to report. `battery_temp_c` is `null` when macOS doesn't report it. A session's `state` is `active`, `waiting` (waiting for the user, with `waiting_ends_at`), or `warning`. Stop reasons include `timer`, `user_stop`, `owner_exited`, `turn_ended`, `superseded`, `waiting_for_you`, `mac_slept`, `battery_floor`, `heat`, `battery_temp`, `max_time`, `power_lost`, `agent_limit`, `policy`, and `safety_reading_unavailable`.

## 8. Integrations

### 8.1 Claude Code hooks

`phin hooks install claude-code` merges hooks into `~/.claude/settings.json`. It makes a backup first, can run twice safely, adds its entries next to existing hooks (for example Orca's), and never changes entries Phin didn't write. Every entry runs the same guarded command with the absolute path of the `phin` link (never the path inside the app bundle, which changes with updates). The command does nothing and exits 0 if Phin has been removed. Shown for a Homebrew install:

```
if [ -x /opt/homebrew/bin/phin ]; then /opt/homebrew/bin/phin hook claude-code; fi
```

```json
{ "hooks": {
  "UserPromptSubmit": [{ "hooks": [{ "type": "command", "command": "<guarded command>" }] }],
  "Stop":             [{ "hooks": [{ "type": "command", "command": "<guarded command>" }] }],
  "Interrupt":        [{ "hooks": [{ "type": "command", "command": "<guarded command>" }] }],
  "Notification":     [{ "matcher": "permission_prompt", "hooks": [{ "type": "command", "command": "<guarded command>" }] }],
  "PostToolUse":      [{ "matcher": "*", "hooks": [{ "type": "command", "command": "<guarded command>" }] }],
  "SessionEnd":       [{ "hooks": [{ "type": "command", "command": "<guarded command>" }] }]
} }
```

- **Host check.** Act only when the verified host in the process ancestry is Claude Code. Other apps that load Claude hooks (Grok Build, formerly Cursor, loads `~/.claude/settings.json` by default) get silence and exit 0.
- **Keys.** Key a turn session by verified Claude process identity, `session_id`, and `prompt_id`. The docs list `prompt_id` as a common field ("absent until the first user input"); confirm it on captured payloads in M5. Require both IDs to start a turn session. Without `prompt_id` the hook starts nothing, and the explicit CLI still works. `UserPromptSubmit` creates or refreshes the matching turn session and ends earlier turn sessions of the same Claude session. It also fires for scheduled tasks, background subagent reports, and cross-session messages, which is one reason installing the hooks sets Claude Code to Always allow. A duplicate event cannot revive a stopped request or reset its deadline. [Claude Code hooks](https://code.claude.com/docs/en/hooks#common-input-fields)
- **Ending.** `Stop` ends the matching turn, unless its `background_tasks` list is not empty; then hold the session until a later `Stop` with none, within the usual caps. `Interrupt` (Esc, recent versions) ends the matching turn; `Stop` doesn't fire on an interrupt. `SessionEnd` ends requests for the matching process and Claude session; it has a 1.5-second budget and isn't documented for a killed terminal, so owner exit is the backstop.
- **Waiting for you.** `Notification` with `permission_prompt` (sent after about six seconds of waiting) starts the 10-minute wait (§6.5). `PostToolUse` and `UserPromptSubmit` clear it.
- **Setup.** Offer installation only for Claude Code versions whose payloads passed the M5 event checks; for other versions, say the version isn't supported yet. Installing sets Claude Code to Always allow, adds its row, and asks for notification permission if not yet asked. Uninstalling, "Remove Phin…", and the Homebrew cask's uninstall remove only Phin's entries.
- **Cost.** The hook writes nothing to stdout (Claude Code adds `UserPromptSubmit` stdout to Claude's context), always exits 0, and stays under 200 ms; typically a few ms, since it runs on every tool call. It submits to the running app with bounded I/O and returns immediately, including while approval is pending.
- **Sandbox.** Claude Code's docs say command hooks "run outside the sandbox, with the same access you have", so they reach the socket without exceptions; M5 verifies this. Phin writes no sandbox settings in 1.0. [Claude Code sandboxing](https://code.claude.com/docs/en/sandboxing)

### 8.2 The agent harness, then Codex and others

**One agent first.** Build the Claude Code integration concretely and take it to roughly 80% production-ready in the beta (§16). Then extract the agent harness from what worked and apply it to every other agent. Codex is the first agent through the harness (M7, 1.0).

- **Harness.** A small adapter per agent maps its events to six engine operations: turn started, activity, waiting for you, turn ended (with a background-work flag), interrupted, and session ended. The shared rules live in `phin-core`, not in adapters: host verification, keying, superseding earlier turns, the waiting timeout, Always allow on install, guarded commands, idempotent install and uninstall with backups, and cleanup on removal.
- **Conformance suite.** Replay recorded real payloads for each supported agent version through its adapter, and run the live checklist: silence, latency, reaching the socket with the agent's sandbox on, duplicate delivery, interrupt, background work, waiting for permission, process exit, and a foreign host. Adding an agent means an adapter, recorded payloads, and a passing checklist.
- **Codex** (`~/.codex/hooks.json`; hooks stable since 0.124 and enabled by default): `UserPromptSubmit` and `Stop` (both carry `turn_id`) start and end turns, `Interrupt` interrupts, `PermissionRequest` starts the wait, `PostToolUse` is activity, and `SessionEnd` ends the session. Key by verified Codex process, `session_id`, and `turn_id`. Codex skips new or changed hooks until the user trusts them once with `/hooks`; setup says so. Codex doesn't document whether hooks run in its sandbox; its source starts them through the shell without the sandbox wrapper. M7 verifies that they reach the socket.
- **Later, through the same harness**, after verifying each tool's events: Gemini CLI (`BeforeAgent`, `AfterAgent`, `SessionEnd`), Grok Build (`beforeSubmitPrompt`, `stop`, `sessionEnd`, or the `grok` CLI's `UserPromptSubmit` and `Stop`), opencode and Amp (plugins). Aider has no hooks.

### 8.3 MCP server (1.1, `phin mcp`, off by default)

| Tool | Input | Result |
|---|---|---|
| `phin_keep_awake` | `reason` (required), `minutes?`, `lid_closed?` | session JSON |
| `phin_release` | `session_id` | ok |
| `phin_status` | — | status JSON |

Turn on "MCP server" in Settings > Automation: "Lets agents ask Phin directly, without the terminal." The MCP process goes through the same caller, permission, and safety checks as the CLI. Bind to the recognized agent process when available; otherwise bind to the `phin mcp` process itself, which lives as long as its client, plus a deadline. MCP servers run outside Claude Code's and Codex's sandboxes. With MCP turned off, `phin mcp` answers calls with an error that points to Automation.

### 8.4 Agent skill (1.1)

Ship `integrations/skill/SKILL.md` with buttons to add it to Claude Code and Codex (user skills in `~/.agents/skills` for Codex). The skill tells agents to:

- run `phin on --for <estimate> --reason "<what>"` before work likely to take more than ~5 minutes, and `phin off` when done;
- check `phin status --json` during long work, and if `stopping` is set, save work and tell the user.

Commands an agent runs inside a sandbox can't reach the socket without changing that tool's settings: Claude Code's `sandbox.network.allowUnixSockets` (exact socket paths) or a Codex rules entry such as `prefix_rule(pattern = ["phin"], decision = "allow")` (experimental). Decide in 1.1 whether to write those or route the skill through MCP.

### 8.5 macOS system surfaces (1.1)

- **App Intents:** Keep awake (with a duration), Stop, Toggle. Used by Shortcuts, Spotlight and Siri.
- **Widgets:** small (status and toggle) and medium (status, agent line, "+30 min", Stop). Interactive, through App Intents.
- **Control Center** (macOS 26): a keep-awake toggle with a status subtitle, a "+30 min" button, and a separate lid-closed control. Each routes to the same engine. [Apple's WidgetKit controls guide](https://developer.apple.com/documentation/widgetkit/creating-controls-to-perform-actions-across-the-system)
- **Show battery temperature** (General, off by default): the battery temperature next to the icon while Phin keeps the Mac awake, when macOS reports it.

## 9. Architecture

```mermaid
flowchart LR
    Controls["Menu and Settings"] --> Host["Swift macOS host"]
    Caller["CLI and agent hooks"] <-->|"JSON-RPC over Unix socket"| Host
    Host <-->|"Commands, facts, effects via UniFFI"| Core["Rust session engine and agent harness"]
    Host <-->|"XPC with code-signing checks"| Helper["Root power helper"]
```

- **`phin-core` (Rust).** One engine owns session and approval policy, safety, deadlines, the agent harness rules, and the status snapshot. It takes commands and platform facts, emits effects, and consumes their results. The clock, storage, and power calls enter through replaceable boundaries. Unit tests can supply fakes.
- **macOS host (Swift).** Embeds the engine through UniFFI. This adapter gathers macOS events, applies power effects, performs the screen lock in the user session, and reports outcomes. SwiftUI renders the engine's snapshot. Settings and notifications submit commands to the same engine (widgets, App Intents and Control Center in 1.1).
- **Protocol.** Use a Rust JSON-RPC 2.0 dispatcher with one JSON message per line on a per-user Unix domain socket. The socket adapter attaches verified platform peer metadata before the dispatcher handles the command. Direct UI and notification approvals and policy writes use the app-owned path.
- **PhinHelper (Swift, root LaunchDaemon via `SMAppService.daemon`):**
  - Expose acquire, renew, release, and status for the narrowly scoped power override, a fixed `sleepNow` operation, and the post-update check (apply, read back, restore). Use connection-bound grants and independently enforce expiry.
  - Verify the app's code signing requirement and that its UID owns the active desktop session before accepting or renewing a grant. Serialize restoration and new grants. [Apple's XPC signing API](https://developer.apple.com/documentation/foundation/nsxpcconnection/setcodesigningrequirement(_:))
  - Restrict privileged changes to the supported power operations and their verified restore paths (§6.4). Scheduled wake belongs to v2.
- **`phin` CLI (Rust):** a thin socket client; hook mode is a subcommand (MCP mode in 1.1). No async runtime: plain blocking socket I/O.
- **Build:** Apple Silicon only (arm64).
- **Bundle layout:**
  - CLI at `Phin.app/Contents/Helpers/phin`. Not `Contents/MacOS`: on a case-insensitive disk, `phin` would clash with the app's own `Phin` executable.
  - Helper binary in `Contents/MacOS/PhinHelper`, its plist in `Contents/Library/LaunchDaemons/`.
  - Widgets in `Contents/PlugIns/PhinWidgets.appex` (1.1).
- **CLI install.** The Homebrew cask links `phin`. For DMG installs, Settings > Automation > Install CLI requests admin authorization for the fixed `/usr/local/bin/phin` link. Keep this operation separate from the power helper.
- **Socket and files:**
  - macOS: `~/Library/Application Support/Phin/` holds `phin.sock`, `settings.json`, `sessions.json` and `history.jsonl` (the local log, capped at seven days or 1 MB; no History screen). If the socket path exceeds the platform's byte limit, use a short path in a verified user-owned private runtime directory.
  - Linux: `$XDG_RUNTIME_DIR/phin.sock`, `$XDG_CONFIG_HOME/phin/`.
  - Windows: named pipe `\\.\pipe\phin`, `%APPDATA%\Phin\`.
- **JSON-RPC methods.** Expose `session.start`, `session.stop`, `session.list`, `hook.event`, `status.get`, and `status.subscribe` on the caller socket. Keep approvals and policy changes on the app-owned path.
- **Restarts.** Recover any outstanding helper restoration first. Within the same boot, revalidate saved approved sessions against owner identity, original deadlines, current safety, and the remaining awake budget before reacquiring power effects. Pending approvals expire when the app exits. After reboot, end the saved sessions and recover power settings before accepting new work.

## 10. Platform notes

### macOS

| Need | API | Root? | Event or poll |
|---|---|---|---|
| Keep awake (idle) | `IOPMAssertionCreateWithName`: `PreventUserIdleSystemSleep`, plus `PreventUserIdleDisplaySleep` for "Keep the screen on". Name = `Phin: <reason>`, visible in `pmset -g assertions` | no | — |
| Lid-closed awake | `pmset -a disablesleep` with verified readback and restoration | yes (helper) | — |
| Lid state | Validate IOPMrootDomain notifications and `AppleClamshellState` initial reading in M0 (the reading works without root on macOS 27.2.1) | no | event |
| Screen lock | Self-lock with the private `SACLockScreenImmediate` (login framework), confirmed with `CGSessionCopyCurrentDictionary` (`CGSSessionScreenIsLocked`); verify both in M0. Fallback: read the delay with `sysadminctl -screenLock status` (works without admin on macOS 27.2.1) | no | event |
| Real sleep | `IORegisterForSystemPower` sleep and wake notifications; deadlines on `mach_continuous_time` | no | event |
| External display | `CGGetOnlineDisplayList` + `CGDisplayIsBuiltin`; `CGDisplayRegisterReconfigurationCallback`. Online displays are required because the active-display list can briefly omit the external display during the clamshell transition. | no | event |
| Display off | `pmset displaysleepnow` | no | — |
| Battery % and power source | `IOPSCopyPowerSourcesInfo` + `IOPSNotificationCreateRunLoopSource` | no | event |
| Battery temperature (optional) | IORegistry `AppleSmartBatteryPack` → `BatteryData` → `Temperature` on macOS 27 (hundredths of °C: 3529 is 35.3 °C); `AppleSmartBattery` → `Temperature` on earlier versions | no | 60 s, only during a session |
| Thermal state | `ProcessInfo.thermalState` + `thermalStateDidChangeNotification` | no | event |
| Low Power Mode | read: `ProcessInfo.isLowPowerModeEnabled` (+ power-state notification); set: `pmset -b lowpowermode 1/0` | set: yes | event |
| Owner process exit | `DispatchSource.makeProcessSource(.exit)` and process start identity | no | event |
| Caller identity | `getpeereid` and `LOCAL_PEERPID` on the socket, plus Darwin process metadata for ancestry and start identity | no | per call |
| CPU °C (display only, v2) | private IOHID sensors; hidden if unavailable | no | 30 s, only while the menu is open |
| Liquid Glass | SwiftUI `glassEffect` on macOS 26+; `.ultraThinMaterial` on 14–15 | — | — |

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
- The app locks the screen with a private but long-standing macOS call and confirms the lock. It never weakens the user's own lock settings.
- Create the caller socket with mode `0600` in a private directory and verify the peer's UID. Scope each request to its authenticated owner. Approvals and settings changes come from the app.
- Agent rules govern cooperative software requesting time through Phin. The desktop account retains control over its own processes. "Always allow apps and scripts" lets any local process of this account keep the Mac awake within the user's limits; it is an explicit user choice.
- Keep the log local. In-app network requests are limited to Sparkle's optional update checks. "Share result" only opens a prefilled GitHub issue in the browser for the user to submit.
- Read only the event name, `session_id`, `prompt_id` or `turn_id`, the notification type, whether background tasks remain, and the project directory (to derive the repo and worktree names) from hook metadata. Discard prompt, transcript, and message fields. Scheduled runs in v2 use names and times only.
- Version `settings.json`, validate it on load, and use atomic writes for durable settings and session snapshots.

## 12. Performance budget

| Metric | Target |
|---|---|
| App bundle | < 10 MB (strip, LTO, no async runtime in the CLI) |
| RAM, idle | < 30 MB |
| CPU, idle | ~0% with default settings |
| CPU, active session | < 0.5% average |
| Menu bar drip | < 0.1% CPU average; no frames while paused |
| `phin on` round trip | < 50 ms for an already authorized lid-open request with the app running |
| Hook handler | < 200 ms, silent; typically a few ms, since it runs on every tool call |

## 13. Localization and accessibility

- English and Vietnamese at 1.0 (String Catalog); the public beta ships in English. Every user-facing string is localizable, CLI messages included.
- Provide 44 pt hit targets for designed controls, visible keyboard focus, VoiceOver labels for glyph-only actions, switch semantics, and text contrast of at least 4.5:1 on glass.
- Verify the duration menu and all five pill tabs by keyboard. Announce changes to lid state, safety warnings, and "Waiting for you" through VoiceOver.
- Use plain words such as "Keep awake" and "Stop keeping awake".

## 14. Distribution and updates

- Apple Silicon only (arm64).
- Developer ID signing, notarization (`notarytool`), stapled DMG on GitHub Releases. The team is a paid Individual membership; create a Developer ID Application certificate before the beta (on 12 Dec 2026 this Mac had only an Apple Development certificate). Gatekeeper and the signature show the account holder's personal name.
- Public beta after M5 as a signed, notarized GitHub pre-release with Sparkle updates (beta channel). 1.0 follows on the stable channel.
- Homebrew cask in `phin-app/homebrew-tap` first; the official cask later. The cask's uninstall runs the same cleanup as "Remove Phin…".
- Sparkle 2 with an EdDSA-signed appcast on GitHub Releases.
- GitHub Actions: build and test on every PR; sign, notarize and release on tags.
- Not on the Mac App Store: the App Store sandbox doesn't allow the privileged helper.

## 15. Testing

- **Core.** Use a fake clock and power adapter for starts, application failures, stops, grace (including clicked stops that skip it), warning recovery, and timer boundaries. Include overlapping sessions, refresh at the cap, sleep and wake on the continuous clock, a real sleep that ends user sessions while agent sessions continue, the pause after "Stop keeping awake", superseded turns, the waiting-for-you timeout, missing observations, and restart with a reused PID.
- **CLI.** Use golden tests for output and exit codes, controlled process trees for caller recognition, and a wrapped command to check exit propagation. Test the two approval deadlines, explicit lid errors, fallback reporting, cancellation, the optional reason for other callers, and exit 5 from inside a sandbox.
- **Harness.** Replay recorded hook payloads per agent version through each adapter. Check host verification (a Claude hook fired by another host does nothing), background tasks, interrupt, waiting for permission, duplicate delivery, and the guarded command with `phin` missing.
- **Platform.** Check real app ↔ CLI IPC, rejected peers, helper journal recovery after partial writes, lost renewals, a concurrent stop during apply, self-lock confirmation and its fallback, the self-test pass and fail paths, and the post-update check. Exercise the signed helper path on a test Mac.
- **Experience.** Walk §4.7 on the native build in English and Vietnamese. Check the smallest supported display, light and dark appearance, Reduce Motion, Reduce Transparency, keyboard navigation, and VoiceOver.
- **Hardware.** Record model, chip, exact macOS build, current power source, connected displays, and the outcome per check in M0 and M4. Rerun the M0 checklist on each new macOS major version before a release marks it tested. Collect beta testers' shared self-test results per model and macOS build.

## 16. Implementation plan

**One target first.** Take one agent (Claude Code) on one platform (macOS on Apple Silicon) end to end to roughly 80% production-ready before generalizing. Then extract the agent harness from what worked and apply it to every other agent, Codex first; later, the same way, to Linux and Windows on the Rust core.

Start with the physical power behavior; M0 decides go or no-go. Build a thin end-to-end lid-open slice next, then production lid safety, then Claude Code and the public beta. Each milestone has a demo and a recorded verification result. The HTML demonstrates the layout; native acceptance uses the built app.

### M0 — Prove lid-closed operation

**Go or no-go.** If lid-closed operation can't pass M0 on macOS 27, stop and rethink the product before M1. Lid-open keep-awake alone doesn't justify Phin.

Use a minimal signed Swift app and bundled helper on the workspace's 14-inch MacBook Pro (M2 Pro, Mac14,9) running macOS 27.2.1. Confirm that macOS reports **Battery Power** before the closed-lid run. Establish the original power values and a recovery path before exercising failure cases.

| Check | Pass condition |
|---|---|
| Closed-lid work | With a confirmed battery source and no external display, a timestamped workload runs for 30 minutes with the lid closed. Confirm the built-in display powers off. |
| Self-lock | On lid close, the app locks the session and confirms the lock within a few seconds; a failed confirmation releases the override and the Mac sleeps. If the private lock call doesn't work, verify the "Immediately" fallback with `sysadminctl -screenLock status`. |
| Authentication | Reopen promptly and confirm authentication is required. Repeat with a long password delay (for example one hour): self-lock must still require a password, and with self-lock turned off in a test build, the fallback must block lid-closed use. |
| Restoration | Normal stop restores and verifies the exact previous values. An app crash and loss of renewals each restore those values within 10 seconds. Releasing with the lid closed is followed by sleep (record whether macOS sleeps by itself). |
| Helper restart and reboot | A restarted helper recovers a pending journal. A reboot with a pending journal restores settings before the app starts. |
| Desktop ownership | Screen lock preserves the active account's valid override. Logout and fast user switching release it. |
| Sleep detection | A real sleep (lid closed without the override, Apple menu > Sleep) is detected through sleep and wake notifications and the continuous clock. |
| Readings | Battery temperature reads from `AppleSmartBatteryPack` → `BatteryData` → `Temperature` on battery, with units confirmed. Closed-lid behavior on battery and on power is compared, to decide whether the self-test must run on battery. |

Record evidence for each check. Use a signed test identity and a bounded test session. If the proof fails, record the blocker and stop for the go/no-go decision.

### M1 — Scaffold the production targets

Install and pin Rust and XcodeGen. Create the Cargo workspace for `core`, `cli`, and `ffi`, plus an XcodeGen project for `Phin` and `PhinHelper` (`PhinWidgets` arrives in 1.1). Build for arm64 only. Choose provisional signing identifiers for development, and keep the existing MIT license.

**Done when** a clean checkout builds the local app, and macOS CI runs the Rust tests and Xcode build with documented commands.

### M2 — Build the first path through menu, engine, and CLI

Connect the SwiftUI welcome and menu to one Rust engine through UniFFI. Implement a manual one-hour lid-open session, confirmed IOKit assertion, stop, expiry, and `phin status`. Use the same snapshot for the menu and the CLI.

**Done when** a user can start from the menu on a Mac without admin approval, see the active assertion in `pmset -g assertions`, read the same state with `phin status`, and observe the assertion disappear on manual stop and expiry. Inject an assertion failure and verify the UI and CLI report it.

### M3 — Implement shared session and safety behavior

Add durations, overlapping sessions, cap tracking, grace (skipped for clicked stops), end actions, the pause after "Stop keeping awake", real-sleep handling on the continuous clock, the local log, and same-boot recovery. Build policy transitions around a fake clock first, then connect lid-open power and thermal observations. Add CLI parsing and transport tests for the remaining commands as their policy paths become available.

**Done when** the engine tests cover every stop condition and cap, including overlapping sessions, a missed read, recovery during a warning, stale apply completion, a real sleep, the pause, and persistence across app restart. Reboot ends saved sessions.

### M4 — Add production lid-closed mode

Implement the verified helper, approval, self-lock with confirmation and fallback, the per-Mac self-test with "Share result", tested-version gating, the post-update checks, readback, renewable grants, and restoration. Connect the stricter limits to current lid, display, battery, and heat readings, with battery temperature as an optional extra. Implement the awake, setup, self-test, fallback, warning, and stopped UI states.

**Done when** the production build repeats M0 and passes the self-test pass and fail paths, charger disconnect with the lid closed, external display changes, recoverable battery and heat warnings, missing-sensor release, and a simulated minor macOS update. Verify that the engine can fall back to lid-open operation for an inherited preference and returns unavailable for an explicit lid-closed request.

### M5 — Claude Code end to end, then the public beta

Finish `phin on`, `off`, `run`, and approval handling. Implement verified caller scope, reasons, per-agent permissions and deadlines, the "Other apps and scripts" row, and the Agent asks panel for both kinds of caller. Install the Claude Code hooks through Automation (§8.1): turn sessions, interrupt, background tasks, waiting for you, superseding, host verification, guarded commands, and cleanup. Build it concretely for Claude Code; don't abstract for other agents yet. Pull Developer ID signing, notarization, and Sparkle forward from M9.

**Done when** CLI output and exit codes match §7, including exit 5 for an unavailable `--lid` request and from inside a sandbox. Other-caller approval expires with the caller's wait, and a recognized request can be approved within five minutes while its process lives. On a supported Claude Code version, a real prompt starts and stops a session; Esc ends it; a background task holds it; a permission prompt ends it after 10 minutes; a hook fired by another host does nothing. Verify hook silence, latency, duplicate delivery, an older prompt's late stop, and process exit. Check that a payload without `prompt_id` starts nothing while the explicit CLI still works.

**Public beta.** Ship a signed, notarized GitHub pre-release with Sparkle updates: lid-closed mode, safety, the CLI, and Claude Code, in English with basic Settings. The target is roughly 80% production-ready for this one agent. Collect self-test results and real hook payloads.

### M6 — Complete the everyday app and Settings

Deliver the five pill tabs, Settings persistence, native materials, the original Phin icon, and both languages. Wire login, screen behavior, menu bar preferences, agent rows with "Show all", and helper and integration removal. Localize the menu and CLI from the same policy outcomes.

**Done when** §4.7 passes on a clean install for the available features. Verify that everyday settings take effect and survive restart.

### M7 — Extract the agent harness and add Codex

Extract the agent harness from the Claude Code integration (§8.2): per-agent adapters over the shared turn rules, and a conformance suite of recorded payloads. Move Claude Code onto it without behavior changes, then add Codex. Finish scoped CLI installation. Back up existing tool configuration and keep install and uninstall idempotent. Show actual install, trust, and permission status in Automation and AI agents.

**Done when** Claude Code passes the conformance suite unchanged, Codex passes it on a supported version, a fresh install has every integration off, the user can turn on each one independently, and repeated setup or cleanup preserves unrelated agent configuration such as Orca's hooks.

### M8 — Verify performance

Check the menu bar glyph at its actual size, the countdown across state transitions (`∞`, waiting, warning, grace), and suspension of the drip when it is hidden or Reduce Motion is on.

**Done when** the menu and CLI agree on session state. Record idle and active CPU, idle memory, packaged size, and CLI and hook latency against §12.

### M9 — Package and release 1.0

Finalize app, helper, and update identities. Sign, notarize, and staple the DMG. Publish the Sparkle appcast and Homebrew cask after install, upgrade, and removal checks.

**Done when** the signed DMG and cask install on a clean Mac, a signed update works, removal restores the helper's power changes and removes Phin's hooks, and release notes list the tested macOS versions and the self-test results shared so far. Include a first-use walkthrough, CLI examples, and guidance for blocked lid-closed use.

**After 1.0.** 1.1 adds widgets, Control Center controls, App Intents and Shortcuts, battery temperature in the menu bar, the MCP server, and the agent skill, plus more agents through the harness as their events are verified.

## 17. Out of scope

Trigger rule engine, gaming and streaming tools, keyboard cleaning, virtual or headless displays, mouse jiggling or "stay active", fan control, disk keep-alive, Wi-Fi tools, a Mac App Store build, Intel Macs.

**Cut from 1.0** (may return with better signals): automatic agent detection, which can't tell an idle agent from a busy one when it keeps child processes such as MCP servers; and quiet detection, which never passes because macOS and other apps always hold some keep-awake assertion.

**1.1** covers widgets, Control Center controls, App Intents and Shortcuts, battery temperature in the menu bar, the MCP server, the agent skill, and more agents through the harness. **v2** covers scheduled agent runs, keep awake while a chosen app runs, wake summaries, phone notifications (including "waiting for you"), CPU temperature, and settings export. **v3** covers a Linux daemon and tray app, then Windows.

## 18. Verification still needed

| Resolve by | Check |
|---|---|
| M0 | Verify the self-lock call and its confirmation, and the "Immediately" fallback. Verify how display sleep behaves under the lid, when the approved daemon starts after reboot, whether macOS sleeps by itself when the override is released with the lid closed, and whether closed-lid behavior differs on battery. [Lock Screen settings](https://support.apple.com/en-sg/guide/mac-help/mchlp2270/mac) · [SMAppService registration](https://developer.apple.com/documentation/servicemanagement/smappservice/register%28%29) |
| M0 and M4 | Confirm the `pmset` override and readback on macOS 27. Confirm battery temperature at `AppleSmartBatteryPack` → `BatteryData` → `Temperature` (units look like hundredths of °C) and sleep detection with the continuous clock. Check the `AppleSmartBattery` → `Temperature` location on macOS 14–26 when a test Mac is available; otherwise treat the temperature as unreported there. [Apple's pmset implementation](https://github.com/apple-oss-distributions/PowerManagement/blob/main/pmset/pmset.m) |
| M5 | Verify Claude Code payloads: `prompt_id` on `UserPromptSubmit` and `Stop`, `background_tasks` on `Stop`, `Interrupt`, `Notification` `permission_prompt` timing, and `PostToolUse` latency. Determine the supported version range. Confirm that a Claude hook fired by Grok Build is ignored, and that hooks reach the socket with Claude Code's sandbox on. |
| Beta | Collect self-test results across MacBook models on macOS 27. |
| M7 | Verify Codex payloads (`turn_id`, `PermissionRequest`, `Interrupt`, `SessionEnd`), the `/hooks` trust flow and whether Phin can detect it, merging next to existing hooks such as Orca's, and that Codex hooks run outside its sandbox and reach the socket. |
| M9 | Confirm release bundle IDs, Developer ID, final GitHub organization and tap, and support URLs before using them in release artifacts. |
| 1.1 | Decide sandbox access for the skill (Claude Code `allowUnixSockets`, Codex rules) or route it through MCP. Verify each additional agent's events before adding it to the harness. |
| v2 and v3 | Verify schedule sources and wake behavior for v2. Verify permissions and platform APIs for Linux and Windows in v3. |

## 19. Notes for coding agents working in this repo

- Read this file first. The rules in §1 override any feature idea.
- One target first: make it work for Claude Code before abstracting. Once the harness exists (M7), agent integrations go through it (§8.2).
- New behavior goes into `phin-core` with tests first; keep the Swift and CLI layers thin.
- Don't add a dependency without saying why in the PR; prefer the standard library and system frameworks.
- Keep the helper tiny. Every new privileged action needs a matching restore path and a test.
- Every user-visible string goes through localization. Keep the words plain. This spec owns the copy.
- Never print to stdout from `phin hook`. Never block an agent.
- Before calling a milestone done, run the tests and the matching manual checklist items, and record the results in the PR.

## 20. Decision log

Design review, 12 Dec 2026. Each line records the decision; the sections above hold the detail.

| # | Decision |
|---|---|
| Q1 | The launch audience is people who run AI agents on MacBooks; the menu stays simple for everyone. |
| Q2 | M0 decides go or no-go: if lid-closed mode fails on macOS 27, rethink before M1. |
| Q3 | Lid-closed mode works on any Apple Silicon MacBook running a tested macOS version, after a one-minute self-test on that Mac. |
| Q4 | Phin locks the Mac itself when the lid closes and confirms it; "Require password: Immediately" is only the fallback. |
| Q5 | Battery temperature is an extra check when macOS reports it; a missing value never blocks lid-closed mode. |
| Q6 | Callers that aren't a recognized agent share an "Other apps and scripts" row with the same choices as agents. |
| Q7 | No leases or heartbeats: every session from an agent, app, or script is bound to a process or has a deadline. |
| Q8 | Installing an agent's hooks sets that agent to Always allow. |
| Q9 | Claude Code hooks add `Interrupt`; a `Stop` with background tasks holds the session; process exit is the backstop. |
| Q10 | "Waiting for you": 10 more minutes on a permission prompt, then end, notify, and let the Mac sleep. |
| Q11 | Sessions started from the app keep the screen on while the lid is open; agent and script sessions never do. |
| Q12 | Widgets, Control Center controls, App Intents and Shortcuts, and the battery-temperature readout move to 1.1. |
| Q13 | Automatic agent detection is cut from 1.0. |
| Q14 | Quiet detection is cut from 1.0. |
| Q15 | A public beta ships right after M5; 1.0 follows M6–M9. Signing and Sparkle move earlier. |
| Q16 | "Share result" after the self-test opens a prefilled GitHub issue; nothing is sent automatically. |
| Q17 | The pill shows `∞` when any session has no end time of its own; the menu shows "Stops by {time} at the latest"; waiting counts down in orange. |
| Q18 | Apple Silicon only. |
| Q19 | `--reason` is optional for other apps and scripts and required for recognized agents. |
| Q20 | The approval panel for other callers names the app the request came from and offers "Always allow apps and scripts". |
| Q21 | The spec owns behavior and copy; the mockup is updated to match. |
| Q22 | The AI agents tab starts with "Other apps and scripts"; agent rows appear on first request or hook install. |
| Q23 | Any stop clicked in the app skips the grace period. |
| Q24 | Lid-closed mode launches on macOS 27 only. |
| Q25 | A silent check runs after minor macOS updates; after a major update, lid-closed mode stays off until tested, then the self-test runs again. |
| Q26 | A real sleep ends the user's sessions; agent sessions continue if the agent is still running; limits restart. |
| Q27 | The awake menu shows up to three agent rows, then "Show all"; hook rows are labeled "repo · worktree". |
| Q28 | "Remove Phin…" and the cask uninstall remove Phin's hook entries; hook commands do nothing if `phin` is gone. |
| Q29 | "Stop keeping awake" pauses automatic requests until the Mac sleeps or the user resumes. |
| Q30 | Codex gets hooks with the same rules in 1.0, trusted once with `/hooks`. |
| Q31 | The agent skill and the MCP server move to 1.1; 1.0 agents use hooks, plus the CLI for people and scripts. |
| Q32 | A Claude Code hook acts only when the verified host is Claude Code. |
| Q33 | One agent first: Claude Code goes to roughly 80% production-ready for the beta; the agent harness then brings Codex in M7, and other agents after. Platforms follow the same pattern. |

Also settled in the review:
- Kept from v1.0.3: Rust core inside a Swift app, macOS 14+ for the app, MIT, no telemetry, English and Tiếng Việt, no Mac App Store build, end actions.
- When the last session ends with the lid closed, Phin restores the sleep setting and puts the Mac to sleep. Low Power Mode is restored only if the user didn't change it.
- The spec no longer promises safe use in a bag; the lid-closed limits still assume it can happen.
- Lid-closed mode stays one global setting. Setup is macOS approval, then the self-test; the Lock Screen step appears only in the fallback.
- No History screen; a small local log remains for status and bug reports.
- "Allow agent requests" turns off every row. "Other apps and scripts" uses the agent defaults (Ask me first, 8 hours); `phin on` without `--for` lasts one hour, and `phin run` until its command exits.
- Notification permission is requested during lid-closed setup or hook installation, never at first launch.
- A new prompt in the same agent session ends its earlier turn sessions. Phin writes no sandbox exceptions in 1.0. Other agents get no installers in 1.0 but are still recognized, including `grok`. Installers never change entries Phin didn't write.
- Mockup fixes where the spec is right: exit 5 for an unavailable explicit lid-closed request, the Lock Screen link (fallback only), counting only closed-lid time toward the battery cap, system orange for warnings, and agent reasons shown word for word.
- Signing needs a Developer ID Application certificate, which shows the account holder's personal name. M1 installs and pins Rust and XcodeGen.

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
