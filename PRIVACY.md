# Privacy Policy — NotiVault

**Effective Date:** December 12, 2026

**NotiVault - Notification History** ("NotiVault") is a 100% offline Windows desktop utility built to help you review, search, copy, and pin your own Windows notifications locally on your device.

## 1. Data Collection
NotiVault does **not** collect, transmit, sell, or share any personal data, notification content, crash logs, analytics, or telemetry. NotiVault makes zero outbound network connections.

## 2. Windows Notification Access (`userNotificationListener`)
When installed from the Microsoft Store (MSIX package), NotiVault requests the Windows `userNotificationListener` capability so it can read toast notifications displayed on your device and save them into your local history.
- Notification titles, message text, application names, and timestamps are stored **exclusively on your PC** in `%LOCALAPPDATA%\NotiVault\history.db`.
- You can grant or revoke notification access at any time in **Windows Settings → Privacy & security → Notifications**.

## 3. User Control & Data Deletion
You remain in complete control of your stored history:
- Delete individual notifications or clear all unpinned history inside the app (**Settings → History Retention**).
- Exclude specific apps via **Ignore** so their notifications are never saved.
- Configure automatic retention cleanup (`7`, `14`, `30`, or `90` days).
- Deleting `%LOCALAPPDATA%\NotiVault\history.db` or uninstalling the app removes local data.

## 4. Contact
If you have questions about this Privacy Policy, please open an issue at:
https://github.com/hntu1995/NotiVault/issues
