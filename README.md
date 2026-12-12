<div align="center">

# NotiVault

**A fast, lightweight, 100% offline Windows 11 notification history manager written in pure Rust.**

[![Platform](https://img.shields.io/badge/Platform-Windows%2011%20(x64)-0078D4?style=for-the-badge&logo=windows11&logoColor=white)](https://github.com/hntu1995/NotiVault/releases)
[![Rust](https://img.shields.io/badge/Built%20With-Rust%20%2B%20egui-DEA584?style=for-the-badge&logo=rust&logoColor=black)](https://www.rust-lang.org/)
[![Storage](https://img.shields.io/badge/Storage-SQLite%20WAL-003B57?style=for-the-badge&logo=sqlite&logoColor=white)](https://sqlite.org/)
[![License](https://img.shields.io/badge/License-MIT-22C55E?style=for-the-badge)](LICENSE)

Never lose a missed verification code, chat ping, build alert, or system toast after Windows Action Center clears it.

[Download Latest Release](https://github.com/hntu1995/NotiVault/releases) · [Screenshots](#screenshots) · [How Capture Works](#how-capture-works) · [Build From Source](#build-from-source)

<br/>

<img src="docs/images/feed-ocean-dark.png" alt="NotiVault Main Feed — Ocean Blue Dark Theme" width="900"/>

</div>

---

## Features

- **Hybrid Windows 11 Notification Capture**
  - **Portable / Unpackaged `.exe` (`WPN DB` mode):** Monitors `%LOCALAPPDATA%\Microsoft\Windows\Notifications\wpndatabase.db` and copies `.db`, `-wal`, and `-shm` into an isolated temp snapshot before reading—so Windows' live `WpnUserService` database is **never locked**.
  - **MSIX-Packaged (`WinRT` mode):** Automatically detects package identity via `GetCurrentPackageFullName` and uses the official `Windows.UI.Notifications.Management.UserNotificationListener` API for real-time events.
- **100% Offline SQLite History + Deduplication**
  - Stores notifications locally at `%LOCALAPPDATA%\NotiVault\history.db` (SQLite WAL mode) with deterministic SHA-256 `dedup_key` uniqueness across polls and capture modes.
- **Instant Search, Sidebar Filters & Date Grouping**
  - Filter by app in the color-coded left sidebar, search across titles, message bodies, and app names, or jump to **Pinned** items from the top summary strip.
  - Notifications group cleanly under `Today`, `Yesterday`, and calendar dates.
- **One-Click Actions & Pin Protection**
  - **Copy** title + body straight to your clipboard (ideal for 2FA/OTP codes and links).
  - **Pin** important alerts in gold so they survive both automatic retention cleanup and *Clear All Unpinned*.
  - **Ignore** noisy apps (and restore them anytime in Settings).
  - **Retention Policy:** Auto-clean unpinned history older than `7 / 14 / 30 / 90 days` or `Never`.
- **4 Accent Themes + Light / Dark / System**
  - Choose between **Ocean Blue**, **Aurora Violet**, **Emerald Mint**, and **Sunset Rose**, synced with Windows 11's `AppsUseLightTheme` and native DWM dark/light titlebars (`Segoe UI` typography).
- **Bilingual UI (English & Tiếng Việt)**
  - Live language switcher across the feed, 4-step User Guide, Settings, toast banners, and Win32 system tray menu.
- **Native Win32 System Tray & Interactive Onboarding**
  - Closing the window (`X`) minimizes cleanly to the Windows 11 tray (`^`) using a fixed `NIF_GUID` (no duplicate ghost tray icons).
  - Includes a **4-step New User Guide** on first launch, accessible anytime from **Guide** in the top bar.

---

## Screenshots

<table>
  <tr>
    <td width="50%" align="center">
      <img src="docs/images/feed-ocean-dark.png" alt="Notification Feed - Ocean Blue Dark"/>
      <br/>
      <sub><b>Main Notification Feed (Ocean Blue — Dark)</b><br/>Summary stat cards, color-coded app avatars, pinned highlights, and one-click Copy/Pin/Ignore/Delete.</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/images/guide-aurora-dark.png" alt="4-Step User Guide - Aurora Violet"/>
      <br/>
      <sub><b>Interactive 4-Step New User Guide (Aurora Violet)</b><br/>First-run walkthrough with live capture diagnostics and quick EN / Tiếng Việt switching.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="docs/images/settings-emerald-light.png" alt="Settings - Emerald Mint Light"/>
      <br/>
      <sub><b>Settings & Theme Swatches (Emerald Mint — Light)</b><br/>Live language, Dark/Light/System mode, 4 color accent presets, retention rules, and ignored apps manager.</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/images/feed-vietnamese-sunset.png" alt="Vietnamese UI - Sunset Rose"/>
      <br/>
      <sub><b>Full Vietnamese Localization / Tiếng Việt (Sunset Rose)</b><br/>Complete Vietnamese translation across the feed, sidebar, User Guide, Settings, and tray menu.</sub>
    </td>
  </tr>
</table>

---

## Download & Quick Start

1. Download **`NotiVault-v0.1.0-windows-x64.exe`** (single standalone ~6.2 MB executable, zero installer or runtime dependencies) or **`NotiVault-v0.1.0-windows-x64.zip`** from the [GitHub Releases](https://github.com/hntu1995/NotiVault/releases) page.
2. Double-click `NotiVault-v0.1.0-windows-x64.exe` to launch.
3. Follow the 4-step **Quick Start Guide** (or click **Skip Guide**).
4. Click **`X`** to minimize NotiVault quietly into the Windows 11 system tray (`^`):
   - **Left-click** the blue bell icon to reopen the window.
   - **Right-click** the tray icon to **Pause / Resume Capture** or **Quit**.

---

## How Capture Works

| Mode | When Used | Mechanism | Requires Packaging? |
| :--- | :--- | :--- | :--- |
| **WPN DB (Default)** | Running `notivault.exe` directly | Polls `wpndatabase.db` + `-wal` mtime/size; copies `.db`/`-wal`/`-shm` to an isolated temp folder and reads read-only | No (zero setup) |
| **WinRT Listener** | Installed via MSIX package | Official `UserNotificationListener` real-time `NotificationChanged` event + initial toast sync | Yes (`msix/AppxManifest.xml`) |

Both backends feed the same SQLite store and SHA-256 deduplication pipeline, so switching between portable `.exe` and MSIX never creates duplicate history entries.

---

## Build From Source

### Prerequisites
- Windows 10/11 (x64)
- [Rust toolchain](https://rustup.rs/) (`cargo` / `rustc`)

### Commands

```powershell
# Clone repository
git clone https://github.com/hntu1995/NotiVault.git
cd NotiVault

# Run unit and integration tests
cargo test

# Run in development mode
cargo run

# Verify local SQLite store + wpndatabase.db snapshot parsing
cargo run -- --self-check

# Build optimized release binary (target\release\notivault.exe)
cargo build --release
```

### Package Standalone Release EXE + ZIP + Checksums

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\build-release.ps1
```

Outputs are generated in `dist\`:
- `dist\NotiVault-v0.1.0-windows-x64.exe`
- `dist\NotiVault-v0.1.0-windows-x64.zip`
- `dist\SHA256SUMS.txt`

### Optional MSIX Packaging (Official WinRT Mode)

Requires the Windows 10/11 SDK (`makeappx.exe` and `signtool.exe`):

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\package-msix.ps1 -SelfSign
```

---

## Project Structure

```text
NotiVault/
├── .github/workflows/
│   └── release.yml              # Tag-triggered Windows x64 GitHub Release workflow
├── docs/
│   ├── design.md                # Architecture & storage specification
│   └── images/                  # Showcase screenshots
├── msix/
│   ├── AppxManifest.xml         # MSIX manifest (userNotificationListener + runFullTrust)
│   └── Assets/                  # MSIX tile & logo PNGs
├── scripts/
│   ├── build-release.ps1        # Builds & packages standalone .exe, .zip, SHA256SUMS.txt
│   ├── package-msix.ps1         # Packages & optionally self-signs MSIX
│   ├── convert-ppm-to-png.py    # Stdlib PPM -> PNG converter for --demo-screenshots
│   └── generate-assets.py       # Generates MSIX icon PNG assets
└── src/
    ├── main.rs                  # Entry point, Win32 single-instance mutex, CLI flags
    ├── lib.rs                   # Library root
    ├── model.rs                 # Domain models, AccentPreset, Language, AppSettings
    ├── store.rs                 # SQLite WAL persistence, search, pin, ignore, retention
    ├── tray.rs                  # Native Win32 Shell_NotifyIconW tray (NIF_GUID + HMENU)
    ├── capture/
    │   ├── mod.rs               # Hybrid capture coordinator & hourly cleanup
    │   ├── winrt.rs             # Official WinRT UserNotificationListener
    │   ├── wpndb.rs             # WAL-safe wpndatabase.db snapshot reader
    │   └── xml.rs               # quick-xml toast parser & FILETIME conversion
    └── ui/
        ├── mod.rs               # eframe::App, navigation, demo screenshot runner
        ├── theme.rs             # 4 accent palettes, per-app colors, Segoe UI, DWM titlebar
        ├── i18n.rs              # English & Vietnamese (Tiếng Việt) localization
        ├── feed.rs              # Top bar, app sidebar, stat cards, notification feed
        ├── guide.rs             # Interactive 4-step New User Guide
        └── settings.rs          # Language, theme, accent swatches, retention, diagnostics
```

---

## Privacy & Data Storage

- **100% Local:** NotiVault makes zero network requests and sends zero telemetry.
- **Database Location:** `%LOCALAPPDATA%\NotiVault\history.db`
- **Pinned Safety:** Retention cleanup (`Run Cleanup Now` and automatic hourly pruning) and `Clear All Unpinned` only delete unpinned items.

## License

Licensed under the [MIT License](LICENSE).
