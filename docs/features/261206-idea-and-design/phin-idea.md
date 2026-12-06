# Phin

*Close the lid. Keep it brewing.*

Phin keeps your Mac awake for a download, render, presentation, or agent task. You can close the lid on a supported MacBook once Phin confirms it's ready. Phin is a small, free, open-source menu bar app with an optional command-line tool.

Version 1.0 of the idea · 6 Dec 2026 · see the [design and build plan](phin-design-spec.md).

---

## The name

A *phin* is the Vietnamese drip coffee filter: a slow drip that keeps you up all night. The name is short and easy to say in any language, and the story is easy to tell. Coffee keeps people awake everywhere, even where nobody knows the word "phin".

When we checked in December 2026, no package manager shipped a `phin` command: Homebrew, apt, winget, Scoop, npm, PyPI and crates.io were all free. The GitHub user name `phin` is taken, so the project will live under the org `phin-app`, which was still free.

## The problem

- A MacBook goes to sleep when you close the lid, unless an external display is attached. `caffeinate` only stops *idle* sleep, so it doesn't help.
- The usual answer, Amphetamine, is closed source and lives in the App Store. The open-source tools are either very complex or don't know about AI agents.
- AI agents (Claude Code, Codex, Cursor and others) now run for hours. They need the Mac awake exactly while they work, and asleep again when they finish, not draining the battery in a bag.

## Who it's for

- **Everyday users.** Keep a download, render, export or presentation going with the lid open or closed. They never need to open Settings.
- **People who use AI agents.** The Mac stays awake while the agents work, within safe limits.
- **Developers.** A CLI with JSON output, hooks and an MCP server.

## Principle #1: lightweight, for every user

1. **The menu stays small.** One main button, a duration picker, and a clear lid status. Preferences live in Settings.
2. **Works on first run.** Start with one button. Approve lid-closed use in macOS when you decide to set it up.
3. **Barely there.** App under 10 MB, under ~30 MB of memory and about 0% CPU when idle. It reacts to events instead of polling.
4. **Opt-in** for anything that needs extra permission or touches other apps.
5. **Not a Swiss Army knife.** No gaming tools, keyboard cleaner, virtual displays, mouse jiggler or fan control.

## How it works

There are two ways to keep the Mac awake:

1. **From the menu bar.** Click **Keep awake for 1 hour** to start. Use the arrow beside the button to choose another duration.
2. **From an AI agent.** The agent runs `phin on --for 2h --reason "run the test suite"`. Hooks can also do this for it, for example in Claude Code. **Agents must always say why**, and the first time a new agent asks, you decide whether to allow it.

Each request becomes a **session**. A session ends at its deadline, when the owner finishes, or when safety rules intervene. After the last session ends normally, Phin allows the Mac to sleep again after up to three minutes of grace.

## What version 1 does

**Keep awake, lid open or closed**
- Lid-closed mode uses a macOS power setting through a small helper. Phin enables it on configurations that pass physical tests for closed-lid work and restoration after a crash or restart.
- The built-in display turns off when you close the lid. When lock on close is enabled, Phin checks that macOS requires authentication immediately. With an external display attached, macOS handles the lid.
- Optional: lid-closed mode only while plugged in.

**Safety, built in**
- Battery floor: lets the Mac sleep at 20%, or 30% with the lid closed.
- Heat: stops at "Hot", or "Warm" with the lid closed. It tries Low Power Mode first.
- Battery temperature over 45 °C, and a maximum time (12 hours, or 4 hours with the lid closed on battery).
- A 60-second warning for configured safety limits. Phin releases lid-closed mode immediately if it loses the readings or approval required to keep it on.

**AI agents**
- Agent requests and unrecognized CLI requests both need a reason.
- Recognized agents can be set to Always allow, Ask me first, or Never, with their own time limit. Requests Phin cannot identify can only be allowed for one session.
- Claude Code hooks, an agent skill, an MCP server (opt-in) and optional automatic detection of known agents.

**A menu bar icon that brews**
- The glass in the icon fills drop by drop as time passes, and is full when time is up.
- A pill next to it counts down, like `00:59`. It shows `∞` while Phin is keeping the Mac awake without a known end time.
- A small drop falls every 3 seconds while Phin is brewing. It stops whenever nobody can see the screen.

**Start from the menu bar**
- The first launch shows where to find Phin and offers **Keep awake for 1 hour**. Lid-closed approval appears when you choose to set it up.
- You can ask Phin to stop untimed sessions when the Mac goes quiet.

**Everything else**
- Control Center controls (macOS 26), desktop widgets and Shortcuts.
- English and Tiếng Việt.
- About page with version info, automatic updates, *Sponsor on GitHub* and *Buy me a coffee*.

## How it compares

- **Amphetamine:** the well-known one. Closed source, from the App Store.
- **Keepresso:** the most complete open-source option, and the one to measure Phin against. It is a native Swift app (GPL-3.0, macOS 14+). Its GitHub page in October 2026 listed:
  - lid-closed mode and safety stops for battery, heat and time;
  - a large trigger engine with many conditions and presets;
  - for AI agents: leases with heartbeats, a CLI, an MCP server and an agent skill; detection of Claude Code, Cursor, Codex, Grok and Antigravity; scheduled AI runs;
  - a menu bar countdown and 15 languages (not Vietnamese);
  - extras such as gaming tools, a keyboard cleaner and a virtual display.
- **Adrafinil:** focused on AI agents, but it needs macOS 26.4 or later.

**Where Phin is different**

1. **Simple.** Start with one button on first launch. The menu shows how long Phin will keep the Mac awake and whether you can close the lid.
2. **You stay in charge of your agents.** Every agent request needs a reason, a new agent needs your approval the first time, each agent has its own time limit, and no agent can go past your safety limits.
3. **No heartbeats.** A session follows the agent's own process. A command that runs for hours never expires halfway, and when the agent quits, the session ends.
4. **Safer by default with the lid closed.** Lid-closed mode has its own, stricter limits, switched on from the start. Phin tries Low Power Mode before stopping and warns 60 seconds ahead.
5. **MIT, not GPL.** Anyone, companies included, can reuse the code.
6. **Vietnamese** alongside English.
7. **Not only macOS.** The Rust core is built so Linux and Windows can follow.

**Where Keepresso is ahead today.** It ships and has users, supports more agents and 15 languages, and has triggers and event hooks (Shortcuts, webhooks, shell commands). Phin doesn't try to match that breadth. Keepresso is a multi-tool for people who like to tune things; Phin is for everyone else: turn it on, close the lid, stay safe.

Phin borrows ideas from the others but never their code.

## How it looks

- **App icon:** a phin on a glass of cà phê sữa, in five flat shapes and three colors (coffee brown, cream, espresso). Default, Dark, Clear and Tinted looks for macOS 26.
- **Menu:** Liquid Glass on macOS 26, with labels like "Keep awake" and "Stop keeping awake".
- **Accent:** coffee brown `#6F4E37`.

## Roadmap

- **v1 (macOS 14+):** start with a physical lid-closed test, then build the one-hour menu flow, production safety, and the Claude Code integration in that order. See the [implementation plan](phin-design-spec.md#16-implementation-plan).
- **v2:** scheduled agent runs (beta), "waiting for you" status for agents, keep awake while a chosen app runs, lid-close sound and wake summary, phone notifications, CPU temperature.
- **v3:** Linux, then Windows, on the same Rust core.

## Open source and distribution

- MIT license, repo at `github.com/phin-app/phin`.
- Signed and notarized DMG, a Homebrew cask (own tap first), and Sparkle updates.
- No telemetry: the only network use is the update check, and you can turn it off.
- Free. Donations are welcome.
