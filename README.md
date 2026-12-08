# Automations

A tiny (~3 MB), dead-simple Windows app for seeing and controlling all the automatic tasks on your PC — **without ever touching Windows Task Scheduler or seeing a single line of code.**

**Free. Open source. No account, no ads, no tracking, no background bloat — uses 0 MB of RAM when closed.**

![Automations Hero Banner](docs/images/Hero-16x9.jpg)

<p align="center">
  <a href="https://github.com/Aussie-App-Studio/automations-app/releases/latest/download/Automations.exe">
    <img src="https://img.shields.io/badge/Download_for_Windows-Automations.exe_(3.1_MB)-2563EB?style=for-the-badge&logo=windows&logoColor=white" alt="Download Automations for Windows" />
  </a>
</p>

<p align="center">
  <a href="https://github.com/Aussie-App-Studio/automations-app/releases/latest">All Releases</a> &nbsp;&middot;&nbsp;
  <a href="https://aussie-app-studio.github.io/automations-app/privacy-policy.html">Privacy Policy</a>
</p>

---

## Getting Started (30 Seconds)

1. Click the blue **Download for Windows** button above to download `Automations.exe`.
2. **Double-click `Automations.exe`** — no installer, no sign-in, no setup wizard.
3. Browse **My Automations** to see what's already scheduled on your PC, or switch to **Suggested Automations** to turn on helpful extras with one click.

> **Note:** Because this is a free indie app without a paid Microsoft signing certificate, Windows SmartScreen may show *"Windows protected your PC"* the first time you open it. Click **More info → Run anyway** to launch.

---

## Why People Use Automations

- **Zero RAM & Zero CPU when closed:** Unlike bloated "PC optimizer" tools, Automations doesn't sit in your system tray eating memory. Close the window and it exits completely — Windows handles your schedules natively.
- **No annoying black window flashes:** Built-in silent runner means your scheduled tasks happen invisibly in the background without Command Prompt flashing on your screen.
- **Clutter-free by default:** Hides noisy browser and app updaters (Edge, Chrome, Brave, Zoom, OneDrive) so **My Automations** shows only the things *you* actually care about.
- **One-click controls:** Run, Stop, Enable, Disable, or Delete any automation in a single click — with a built-in **Relaunch as Admin** button if a system task needs permission.

---

## 20+ Optional "Suggested Automations"

Everything in the **Suggested Automations** tab is **off by default** — turn on only what helps you:

- **Smart App Control:** Pause Teams, Viber, or idle background apps (Steam, Discord, Spotify, Zoom) at night — *only* when you're not actively using them, on a call, or downloading a game.
- **Storage & Tidy PC:** Safely move 30-day-old Downloads to the Recycle Bin, sort old Downloads by file type, clean stale temp files & idle app caches, or archive old Desktop screenshots.
- **Peace of Mind & Hardware Health:** Weekly silent app updates, local settings backup (`Documents\My PC Backups`), automatic System Restore points, SSD/drive health warnings, and Low Disk Space alerts.
- **Comfort & Focus:** Automatic Dark/Light mode (7 AM / 7 PM), Quiet Night power plan, overnight speaker mute, and 20-20-20 eye-break reminders.

---

## Privacy & Transparency

Automations runs **100% locally** on your Windows PC. It makes **zero internet requests**, collects **no personal data**, and has **no analytics or telemetry**.

Read the full Privacy Policy here: [aussie-app-studio.github.io/automations-app/privacy-policy.html](https://aussie-app-studio.github.io/automations-app/privacy-policy.html) (or [docs/privacy-policy.html](docs/privacy-policy.html)).

---

<details>
<summary>For developers: building from source</summary>

Requires the Rust toolchain on Windows:

```powershell
cargo build --release
```

The standalone executable is compiled to `target\release\automations.exe`.

</details>
