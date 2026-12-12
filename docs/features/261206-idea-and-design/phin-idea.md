# Phin

*Close the lid. Keep it brewing.*

Phin keeps your Mac awake for a download, render, presentation, or agent task. On an Apple Silicon MacBook, you can close the lid once Phin has checked that this works on your Mac. Phin is a small, free, open-source menu bar app with an optional command-line tool.

Version 1.1 of the idea · 12 Dec 2026, updated after the design review · see the [design and build plan](phin-design-spec.md) and its [decision log](phin-design-spec.md#20-decision-log).

---

## The name

A *phin* is the Vietnamese drip coffee filter: a slow drip that keeps you up all night. The name is short and easy to say in any language, and the story is easy to tell. Coffee keeps people awake everywhere, even where nobody knows the word "phin".

When we checked in December 2026, no package manager shipped a `phin` command: Homebrew, apt, winget, Scoop, npm, PyPI and crates.io were all free. The GitHub user name `phin` is taken, so the project will live under the org `phin-app`, which was still free.

## The problem

- A MacBook goes to sleep when you close the lid, unless an external display is attached. `caffeinate` only stops *idle* sleep, so it doesn't help.
- The usual answer, Amphetamine, is closed source and lives in the App Store. The open-source tools are either very complex or don't know about AI agents.
- AI agents such as Claude Code and Codex now run for hours, often while nobody is watching. They need the Mac awake exactly while they work, and asleep again when they finish or stop to wait for you.

## Who it's for

- **People who run AI agents on a MacBook.** Close the lid and let the agent work. The Mac sleeps again when the work is done, or when the agent has waited for you too long. The first release is for them, starting with Claude Code.
- **Everyday users.** Keep a download, render, export or presentation going with the lid open or closed. They never need to open Settings.
- **Developers.** A CLI with JSON output, and hooks for agent tools.

Everyone gets the same simple menu.

## Principle #1: lightweight, for every user

1. **The menu stays small.** One main button, a duration picker, and a clear lid status. Preferences live in Settings.
2. **Works on first run.** Start with one button. Approve lid-closed use in macOS when you decide to set it up.
3. **Barely there.** App under 10 MB, under ~30 MB of memory and about 0% CPU when idle. It reacts to events instead of polling.
4. **Opt-in** for anything that needs extra permission or touches other apps.
5. **Not a Swiss Army knife.** No gaming tools, keyboard cleaner, virtual displays, mouse jiggler or fan control.

## How it works

There are three ways to keep the Mac awake:

1. **From the menu bar.** Click **Keep awake for 1 hour** to start. Use the arrow beside the button to choose another duration.
2. **From an AI agent.** Turn on Phin's hooks for Claude Code once. From then on, Phin keeps the Mac awake from the moment you send a prompt until Claude Code finishes, you interrupt it, or it has waited 10 minutes for your permission. Turning the hooks on counts as your approval. Codex works the same way in 1.0.
3. **From Terminal or a script.** Run `phin on --for 2h`, or wrap a command: `phin run -- make test`. The first time, Phin asks whether to allow it.

Phin always shows who is asking and why: the agent's reason, the project for hooks, or the command for a script.

Each request becomes a **session**. A session ends at its deadline, when its owner finishes or quits, or when a safety limit is reached. After the last session ends on its own, Phin lets the Mac sleep again after up to three minutes of grace. **Stop keeping awake** stops everything at once, and agents can't start again until the Mac has slept or you choose **Resume**.

## What version 1 does

**Keep awake, lid open or closed**
- Lid-closed mode uses a macOS power setting through a small helper. It works on Apple Silicon MacBooks running a macOS version this release of Phin has been tested on (macOS 27 at launch).
- A one-minute self-test checks it on your Mac first: close the lid, wait about 30 seconds, open it. Phin says "You can close the lid" only after the test passes. If it fails, you can share the result as a prefilled GitHub issue.
- When the lid closes, Phin locks the Mac itself and makes sure it's locked. If it can't, it turns lid-closed mode off and lets the Mac sleep. The built-in display turns off. With an external display attached, macOS handles the lid.
- After a macOS update, Phin checks the setting again before the next lid-closed session. After a major update, lid-closed mode waits for a Phin release that has been tested on it.
- Optional: lid-closed mode only while plugged in.

**Safety, built in**
- Battery floor: lets the Mac sleep at 20%, or 30% with the lid closed.
- Heat: stops at "Hot", or "Warm" with the lid closed. It tries Low Power Mode first.
- Battery temperature over 45 °C, when macOS reports it.
- A maximum time: 12 hours, or 4 hours of lid-closed time on battery.
- A 60-second warning before a safety stop. Phin releases lid-closed mode immediately if it loses a reading or approval it needs.
- If the Mac really goes to sleep, your sessions end and the menu tells you why.

**AI agents, other apps and scripts**
- Hooks for Claude Code first, then Codex, both built on one shared agent harness.
- Each agent can be set to Always allow, Ask me first, or Never, with its own time limit. Terminal, scripts and other apps share one "Other apps and scripts" setting with the same choices.
- **Waiting for you.** When an agent stops to ask for your permission, Phin gives it 10 more minutes, then lets the Mac sleep and tells you.
- Agents never keep the screen on, and never go past your safety limits.

**A menu bar icon that brews**
- The glass in the icon fills drop by drop as time passes, and is full when time is up.
- A pill next to it counts down, like `00:59`. While a session has no end time, such as an agent at work, it shows `∞`, and the menu says when Phin will stop at the latest.
- A small drop falls every 3 seconds while Phin is brewing. It stops whenever nobody can see the screen.

**Start from the menu bar**
- The first launch shows where to find Phin and offers **Keep awake for 1 hour**. Lid-closed setup starts only when you choose it.

**Everything else**
- English and Tiếng Việt.
- About page with version info, automatic updates, *Sponsor on GitHub* and *Buy me a coffee*.
- **Remove Phin…** restores your sleep settings and removes Phin's hooks from your agent tools.

**Coming in 1.1:** desktop widgets, Control Center controls (macOS 26), Shortcuts, battery temperature in the menu bar, an MCP server and an agent skill, and more agents.

## How it compares

- **Amphetamine:** the well-known one. Closed source, from the App Store.
- **Keepresso:** the most complete open-source option, and the one to measure Phin against. It is a native Swift app (GPL-3.0, macOS 14+). Its GitHub page in October 2026 listed:
  - lid-closed mode and safety stops for battery, heat and time;
  - a large trigger engine with many conditions and presets;
  - for AI agents: leases with heartbeats, a CLI, an MCP server and an agent skill; detection of Claude Code, Cursor, Codex, Grok and Antigravity; scheduled AI runs;
  - a menu bar countdown and 15 languages (not Vietnamese);
  - extras such as gaming tools, a keyboard cleaner and a virtual display.
- **Adrafinil:** focused on AI agents, but it needs macOS 26.4 or later.

Keeping a Mac awake with the lid open is already free: `caffeinate`, KeepingYouAwake, and agent apps that run `caffeinate` while they work. Phin's reason to exist is a lid-closed mode that is safe and knows about agents. That's why the build starts by proving lid-closed mode works.

**Where Phin is different**

1. **Simple.** Start with one button on first launch. The menu shows how long Phin will keep the Mac awake and whether you can close the lid.
2. **You stay in charge of your agents.** Phin shows who is asking and why, asks the first time (turning on an agent's hooks counts as yes), gives each agent its own time limit, and never lets an agent go past your safety limits.
3. **No heartbeats.** Every agent or script session follows a process or has a deadline. An agent's session follows its own process, so a command that runs for hours never expires halfway, and when the agent quits, the session ends.
4. **Safer by default with the lid closed.** Lid-closed mode turns on only after a self-test on your own Mac, with its own, stricter limits from the start. Phin locks the Mac itself, tries Low Power Mode before stopping, warns 60 seconds ahead, and won't keep the Mac awake for an agent stuck waiting for you.
5. **MIT, not GPL.** Anyone, companies included, can reuse the code.
6. **Vietnamese** alongside English.
7. **Not only macOS, eventually.** The Rust core is built so Linux and Windows can follow once the Mac app works end to end.

**Where Keepresso is ahead today.** It ships and has users, supports more agents and 15 languages, and has triggers and event hooks (Shortcuts, webhooks, shell commands). Phin doesn't try to match that breadth. Keepresso is a multi-tool for people who like to tune things; Phin is for everyone else: turn it on, close the lid, stay safe.

Phin borrows ideas from the others but never their code.

## How it looks

- **App icon:** a phin on a glass of cà phê sữa, in five flat shapes and three colors (coffee brown, cream, espresso). Default, Dark, Clear and Tinted looks for macOS 26.
- **Menu:** Liquid Glass on macOS 26, with labels like "Keep awake" and "Stop keeping awake".
- **Accent:** coffee brown `#6F4E37`.

## Roadmap

**One target first.** Build for one agent (Claude Code) on one platform (macOS on Apple Silicon), and get it to about 80% production-ready before generalizing. Then turn what worked into an agent harness and bring in the other agents, Codex first. Linux and Windows follow the same way, on the same Rust core.

- **Go or no-go first:** prove on a real MacBook that lid-closed mode works on macOS 27, including the lock and putting the sleep setting back. If it doesn't, rethink Phin before building the app.
- **Public beta:** lid-closed mode, safety limits, the CLI and the Claude Code hooks, in English, as a signed GitHub pre-release with automatic updates.
- **1.0:** the full Settings window, Tiếng Việt, the agent harness with Codex, performance checks, and the Homebrew cask. See the [implementation plan](phin-design-spec.md#16-implementation-plan).
- **1.1:** widgets, Control Center, Shortcuts, battery temperature in the menu bar, an MCP server and an agent skill, and more agents through the harness.
- **v2:** scheduled agent runs (beta), keep awake while a chosen app runs, lid-close sound and wake summary, phone notifications, CPU temperature.
- **v3:** Linux, then Windows, on the same Rust core.

## Open source and distribution

- MIT license, repo at `github.com/phin-app/phin`.
- For Apple Silicon Macs with macOS 14 or later. Lid-closed mode needs a tested macOS version: macOS 27 at launch.
- Signed and notarized DMG, a Homebrew cask (own tap first), and Sparkle updates.
- No telemetry: the only network use is the update check, and you can turn it off. Self-test results leave your Mac only if you submit the prefilled issue yourself.
- Free. Donations are welcome.
