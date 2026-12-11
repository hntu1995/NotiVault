use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use rusqlite::types::ValueRef;
use rusqlite::{Connection, OpenFlags};

use crate::capture::xml::{clean_aumid_display_name, filetime_to_unix_ms, parse_toast_xml};
use crate::model::{CaptureSource, RawNotification};

/// Resolves `%LOCALAPPDATA%\Microsoft\Windows\Notifications\wpndatabase.db`.
pub fn default_wpndb_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|base| {
        PathBuf::from(base)
            .join("Microsoft")
            .join("Windows")
            .join("Notifications")
            .join("wpndatabase.db")
    })
}

/// Lightweight metadata signature of `wpndatabase.db` + `-wal` to detect updates without copying.
pub fn file_change_signature(db_path: &Path) -> Option<(u64, i64, u64, i64)> {
    let main_meta = fs::metadata(db_path).ok()?;
    let main_len = main_meta.len();
    let main_mod = main_meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| i64::try_from(d.as_nanos()).unwrap_or(0))
        .unwrap_or(0);

    let wal_path = sibling_path(db_path, "-wal");
    let (wal_len, wal_mod) = fs::metadata(&wal_path)
        .ok()
        .map(|m| {
            let len = m.len();
            let modified = m
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| i64::try_from(d.as_nanos()).unwrap_or(0))
                .unwrap_or(0);
            (len, modified)
        })
        .unwrap_or((0, 0));

    Some((main_len, main_mod, wal_len, wal_mod))
}

fn sibling_path(db_path: &Path, suffix: &str) -> PathBuf {
    let mut os = db_path.as_os_str().to_os_string();
    os.push(suffix);
    PathBuf::from(os)
}

/// Copies `source_db` (and its `-wal` / `-shm` sidecars if present) into an isolated temporary
/// directory, opens the copy read-only, and extracts toast notifications.
///
/// This never acquires a SQLite lock on Windows' live `WpnUserService` database.
pub fn read_wpndb_snapshot(source_db: &Path) -> Result<Vec<RawNotification>, String> {
    if !source_db.exists() {
        return Err(format!("wpndatabase.db not found at {}", source_db.display()));
    }

    let snapshot_root = std::env::temp_dir().join("NotiVaultSnapshots");
    let _ = fs::create_dir_all(&snapshot_root);
    let temp_dir = tempfile::Builder::new()
        .prefix("snap-")
        .tempdir_in(&snapshot_root)
        .map_err(|e| format!("Failed to create snapshot dir: {e}"))?;

    let dst_db = temp_dir.path().join("wpndatabase.db");
    fs::copy(source_db, &dst_db)
        .map_err(|e| format!("Failed to snapshot wpndatabase.db: {e}"))?;

    for suffix in ["-wal", "-shm"] {
        let src_sidecar = sibling_path(source_db, suffix);
        if src_sidecar.exists() {
            let dst_sidecar = sibling_path(&dst_db, suffix);
            // Best-effort sidecar copy; Windows may rotate WAL between checks
            let _ = fs::copy(&src_sidecar, &dst_sidecar);
        }
    }

    let conn = Connection::open_with_flags(
        &dst_db,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|e| format!("Failed to open wpndatabase snapshot: {e}"))?;

    let mut stmt = conn
        .prepare(
            "SELECT
                n.ArrivalTime,
                n.Payload,
                COALESCE(h.PrimaryId, 'Unknown') AS app_id,
                (SELECT ha.AssetValue
                 FROM HandlerAssets ha
                 WHERE ha.HandlerId = n.HandlerId AND ha.AssetKey = 'DisplayName'
                 LIMIT 1) AS display_name
             FROM Notification n
             LEFT JOIN NotificationHandler h ON n.HandlerId = h.RecordId
             WHERE LOWER(COALESCE(n.Type, '')) = 'toast'
               AND n.Payload IS NOT NULL
             ORDER BY n.ArrivalTime DESC
             LIMIT 500",
        )
        .map_err(|e| format!("Failed to prepare wpndatabase query: {e}"))?;

    let mut rows = stmt
        .query([])
        .map_err(|e| format!("Failed to query wpndatabase snapshot: {e}"))?;

    let mut results = Vec::new();
    while let Some(row) = rows
        .next()
        .map_err(|e| format!("Failed reading wpndatabase row: {e}"))?
    {
        let arrival_time: i64 = row.get(0).unwrap_or(0);
        let payload_str = match row.get_ref(1) {
            Ok(ValueRef::Blob(bytes)) => String::from_utf8_lossy(bytes).into_owned(),
            Ok(ValueRef::Text(bytes)) => String::from_utf8_lossy(bytes).into_owned(),
            _ => continue,
        };
        let app_id: String = row.get(2).unwrap_or_else(|_| "Unknown".to_string());
        let display_name: Option<String> = row.get(3).ok().flatten();

        let (title, body) = parse_toast_xml(&payload_str);
        if title.trim().is_empty() && body.trim().is_empty() {
            continue;
        }

        let app_name = match display_name {
            Some(name)
                if !name.trim().is_empty()
                    && !name.starts_with("ms-resource:")
                    && !name.starts_with('@') =>
            {
                name.trim().to_string()
            }
            _ => clean_aumid_display_name(&app_id),
        };

        results.push(RawNotification {
            app_id,
            app_name,
            title,
            body,
            received_at: filetime_to_unix_ms(arrival_time),
            source: CaptureSource::WpnDb,
        });
    }

    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_synthetic_windows11_wpndatabase_snapshot() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("wpndatabase.db");

        let conn = Connection::open(&db_path).unwrap();
        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            CREATE TABLE NotificationHandler (
                RecordId INTEGER PRIMARY KEY,
                PrimaryId TEXT
            );
            CREATE TABLE HandlerAssets (
                HandlerId INTEGER,
                AssetKey TEXT,
                AssetValue TEXT
            );
            CREATE TABLE Notification (
                Id INTEGER PRIMARY KEY,
                HandlerId INTEGER,
                Type TEXT,
                Payload BLOB,
                ArrivalTime INTEGER
            );
            ",
        )
        .unwrap();

        conn.execute(
            "INSERT INTO NotificationHandler (RecordId, PrimaryId) VALUES
             (1, 'Microsoft.Teams_8wekyb3d8bbwe!App'),
             (2, 'Microsoft.ScreenSketch_8wekyb3d8bbwe!App')",
            [],
        )
        .unwrap();

        conn.execute(
            "INSERT INTO HandlerAssets (HandlerId, AssetKey, AssetValue) VALUES
             (1, 'DisplayName', 'Microsoft Teams'),
             (2, 'DisplayName', 'ms-resource:AppName')",
            [],
        )
        .unwrap();

        let ft_2026: i64 = 1_767_225_600 * 10_000_000 + 116_444_736_000_000_000;

        conn.execute(
            "INSERT INTO Notification (Id, HandlerId, Type, Payload, ArrivalTime) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![
                10,
                1,
                "toast",
                b"<toast><visual><binding><text>Standup</text><text>Starts in 5 min</text></binding></visual></toast>".to_vec(),
                ft_2026
            ],
        )
        .unwrap();

        // ms-resource display name should fall back to cleaned AUMID
        conn.execute(
            "INSERT INTO Notification (Id, HandlerId, Type, Payload, ArrivalTime) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![
                11,
                2,
                "toast",
                b"<toast><visual><binding><text>Screenshot saved</text></binding></visual></toast>".to_vec(),
                ft_2026 + 10_000_000
            ],
        )
        .unwrap();

        // Non-toast row must be ignored
        conn.execute(
            "INSERT INTO Notification (Id, HandlerId, Type, Payload, ArrivalTime) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![12, 1, "badge", b"<badge value='3'/>".to_vec(), ft_2026 + 20_000_000],
        )
        .unwrap();
        drop(conn);

        let items = read_wpndb_snapshot(&db_path).unwrap();
        assert_eq!(items.len(), 2);

        // Ordered DESC by ArrivalTime
        assert_eq!(items[0].app_name, "ScreenSketch");
        assert_eq!(items[0].title, "Screenshot saved");
        assert_eq!(items[0].body, "");

        assert_eq!(items[1].app_name, "Microsoft Teams");
        assert_eq!(items[1].title, "Standup");
        assert_eq!(items[1].body, "Starts in 5 min");
        assert_eq!(items[1].received_at, 1_767_225_600_000);
        assert_eq!(items[1].source, CaptureSource::WpnDb);
    }
}
