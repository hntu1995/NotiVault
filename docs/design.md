# NotiVault — Design Specification

## Overview
NotiVault is a lightweight, pure-Rust Windows 11 notification history utility built with `eframe`/`egui`, `tray-icon`, `rusqlite` (bundled SQLite), and `windows`.

## Architecture
- `src/model.rs`: Shared domain types (`RawNotification`, `NotificationRecord`, `AppSummary`, `IgnoredApp`, `AppSettings`, `QueryFilter`, `CaptureSource`, `CaptureStatus`, `ThemeMode`).
- `src/store.rs`: SQLite WAL-mode persistence at `%LOCALAPPDATA%\NotiVault\history.db`, deduplication (`UNIQUE` SHA-256 `dedup_key`), instant search, per-app filtering, pinning, ignore rules, and retention cleanup (preserving pinned items).
- `src/capture/`:
  - `mod.rs`: Hybrid capture coordinator (`has_package_identity()` via `GetCurrentPackageFullName`), periodic retention cleanup, and UI repaint signaling.
  - `winrt.rs`: Official WinRT `Windows.UI.Notifications.Management.UserNotificationListener` listener for MSIX-packaged runs, with Windows Notification Privacy Settings deep-link.
  - `wpndb.rs`: WAL-safe snapshot reader for `%LOCALAPPDATA%\Microsoft\Windows\Notifications\wpndatabase.db` (copies `.db`, `-wal`, and `-shm` into an isolated temp directory before opening read-only).
  - `xml.rs`: Pure-Rust toast XML parser (`quick-xml`), `FILETIME` to Unix ms conversion, and AUMID display name cleanup.
- `src/tray.rs`: Programmatic RGBA icon, system tray menu (`Open NotiVault`, status line, `Pause/Resume Capture`, `Quit`), and direct Win32 `HWND` show/focus/close wakeups.
- `src/ui/`: Windows 11 Fluent-styled `egui` UI (`Segoe UI`, OS dark/light detection, DWM immersive dark titlebar), 2-pane feed with sticky date headers, one-click copy, pin/unpin, ignore app, delete, and settings view.
- `msix/` & `scripts/package-msix.ps1`: Optional MSIX packaging manifest (`userNotificationListener` + `runFullTrust`) and packaging script.
