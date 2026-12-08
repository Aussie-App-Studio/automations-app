# Automations

A lightweight, native Rust desktop UI (~3.1 MB, zero RAM/CPU when closed) for viewing, managing, and toggling Windows Task Scheduler automations — without console window flashes.

## Features

- **Tiny & Zero Background Overhead:** Single standalone `automations.exe` compiled with `egui`/`eframe`. Exits completely when closed.
- **Three Clean Views:**
  - **My Automations** — Your active personal automations (hides noisy browser/app updaters).
  - **Suggested Automations** — Ready-to-use, off-by-default automations with plain-English descriptions and one-click **Enable**.
  - **All Tasks** — Every task in the root Windows Task Scheduler folder.
- **One-Click Controls:** Run, Stop, Enable/Disable, inspect commands, open linked scripts, create new silent (`conhost.exe --headless`) automations, and relaunch as Admin when needed.
- **Bundled Scripts (`scripts/`):** Includes 25+ silent PowerShell automation scripts (smart active-use Teams/Viber control, nightly idle app sweep, weekly `winget` updates, local PC settings backup, auto theme schedule, drive health watchdog, and more).

## Build & Install (Windows)

```powershell
cargo build --release
```

The optimized binary is output to `target\release\automations.exe`.
