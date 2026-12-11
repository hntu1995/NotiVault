# NotiVault

A lightweight Windows 11 notification history app written in pure Rust (`eframe`/`egui`, `tray-icon`, `rusqlite`, `windows`).

## Features

- **Hybrid Notification Capture:**
  - **WinRT `UserNotificationListener`** when packaged with MSIX identity.
  - **WAL-safe `wpndatabase.db` snapshot fallback** when run unpackaged (`cargo run` or portable `.exe`), copying `.db`, `-wal`, and `-shm` to an isolated temp folder so Windows' live `WpnUserService` database is never locked.
- **SQLite Persistence & Deduplication:** Stores history at `%LOCALAPPDATA%\NotiVault\history.db` (WAL mode) with deterministic SHA-256 deduplication across polls and backends.
- **Search, Filter & Organize:** Instant search across title, body, and app name; per-app sidebar filter with counts; sticky date headers (`Today`, `Yesterday`, date); one-click copy; pin/unpin; delete; per-app ignore list; and configurable retention cleanup (preserving pinned items).
- **Windows 11 Tray Integration:** Minimizes to the system tray on close, restores cleanly via Win32 `HWND`, detects Windows dark/light theme (`AppsUseLightTheme`), and applies DWM immersive dark titlebar styling with `Segoe UI`.

## Build & Run

```powershell
# Run tests
cargo test

# Run in dev mode (unpackaged WPN DB mode)
cargo run

# Build optimized release binary
cargo build --release
```

The release executable is output to `target\release\notivault.exe`.

## Optional MSIX Packaging (WinRT Mode)

To package NotiVault with MSIX identity and `userNotificationListener` capability:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\package-msix.ps1 -SelfSign
```
