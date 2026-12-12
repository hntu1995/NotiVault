use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection, OptionalExtension, Result as SqlResult};

use crate::model::{
    AccentPreset, AppSettings, AppSummary, CaptureSource, IgnoredApp, Language,
    NotificationRecord, QueryFilter, RawNotification, ThemeMode,
};

pub struct Store {
    conn: Connection,
    db_path: Option<PathBuf>,
}

impl Store {
    /// Returns the default database path under `%LOCALAPPDATA%\NotiVault\history.db`.
    pub fn default_db_path() -> PathBuf {
        let base = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        base.join("NotiVault").join("history.db")
    }

    /// Opens or creates the persistent SQLite store at the default Windows user data location.
    pub fn open_default() -> SqlResult<Self> {
        let path = Self::default_db_path();
        Self::open(&path)
    }

    /// Opens or creates a SQLite store at `path`.
    pub fn open(path: &Path) -> SqlResult<Self> {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let conn = Connection::open(path)?;
        let store = Self {
            conn,
            db_path: Some(path.to_path_buf()),
        };
        store.init_pragmas_and_schema()?;
        Ok(store)
    }

    /// Opens an isolated in-memory SQLite store (used for tests).
    pub fn open_in_memory() -> SqlResult<Self> {
        let conn = Connection::open_in_memory()?;
        let store = Self {
            conn,
            db_path: None,
        };
        store.init_pragmas_and_schema()?;
        Ok(store)
    }

    pub fn db_path(&self) -> Option<&Path> {
        self.db_path.as_deref()
    }

    fn init_pragmas_and_schema(&self) -> SqlResult<()> {
        self.conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS notifications (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                dedup_key TEXT NOT NULL UNIQUE,
                app_id TEXT NOT NULL,
                app_name TEXT NOT NULL,
                title TEXT NOT NULL,
                body TEXT NOT NULL,
                received_at INTEGER NOT NULL,
                pinned INTEGER NOT NULL DEFAULT 0,
                source TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_notif_received_at
                ON notifications(received_at DESC);
            CREATE INDEX IF NOT EXISTS idx_notif_app_received
                ON notifications(app_id, received_at DESC);
            CREATE INDEX IF NOT EXISTS idx_notif_pinned
                ON notifications(pinned DESC, received_at DESC);

            CREATE TABLE IF NOT EXISTS ignored_apps (
                app_id TEXT PRIMARY KEY,
                app_name TEXT NOT NULL,
                created_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            ",
        )?;
        Ok(())
    }

    /// Inserts captured notifications in a single transaction, skipping ignored apps,
    /// empty notifications, and existing duplicates. Returns newly inserted count.
    pub fn insert_batch(&mut self, items: &[RawNotification]) -> SqlResult<usize> {
        if items.is_empty() {
            return Ok(0);
        }

        let ignored = self.load_ignored_app_ids()?;
        let tx = self.conn.transaction()?;
        let mut inserted = 0usize;

        {
            let mut stmt = tx.prepare_cached(
                "INSERT OR IGNORE INTO notifications
                 (dedup_key, app_id, app_name, title, body, received_at, pinned, source)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7)",
            )?;

            for item in items {
                if ignored.contains(&item.app_id) {
                    continue;
                }
                if item.title.trim().is_empty() && item.body.trim().is_empty() {
                    continue;
                }
                let dedup = item.dedup_key();
                let changed = stmt.execute(params![
                    dedup,
                    item.app_id,
                    item.app_name,
                    item.title,
                    item.body,
                    item.received_at,
                    item.source.as_str(),
                ])?;
                inserted += changed;
            }
        }

        tx.commit()?;
        Ok(inserted)
    }

    fn load_ignored_app_ids(&self) -> SqlResult<HashSet<String>> {
        let mut stmt = self.conn.prepare("SELECT app_id FROM ignored_apps")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        let mut set = HashSet::new();
        for row in rows {
            set.insert(row?);
        }
        Ok(set)
    }

    /// Queries stored notifications using optional search, app_id, and pinned filters.
    pub fn query_notifications(&self, filter: &QueryFilter) -> SqlResult<Vec<NotificationRecord>> {
        let mut sql = String::from(
            "SELECT id, dedup_key, app_id, app_name, title, body, received_at, pinned, source
             FROM notifications
             WHERE 1=1",
        );
        let mut bound: Vec<rusqlite::types::Value> = Vec::new();

        if let Some(ref app_id) = filter.app_id {
            sql.push_str(" AND app_id = ?");
            bound.push(rusqlite::types::Value::Text(app_id.clone()));
        }

        if filter.pinned_only {
            sql.push_str(" AND pinned = 1");
        }

        let trimmed_search = filter.search.trim();
        if !trimmed_search.is_empty() {
            let escaped = escape_like_pattern(&trimmed_search.to_lowercase());
            let pattern = format!("%{escaped}%");
            sql.push_str(
                " AND (LOWER(title) LIKE ? ESCAPE '\\'
                    OR LOWER(body) LIKE ? ESCAPE '\\'
                    OR LOWER(app_name) LIKE ? ESCAPE '\\')",
            );
            bound.push(rusqlite::types::Value::Text(pattern.clone()));
            bound.push(rusqlite::types::Value::Text(pattern.clone()));
            bound.push(rusqlite::types::Value::Text(pattern));
        }

        let limit = i64::try_from(filter.limit.max(1)).unwrap_or(500);
        sql.push_str(" ORDER BY received_at DESC, id DESC LIMIT ?");
        bound.push(rusqlite::types::Value::Integer(limit));

        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(bound), |row| {
            let source_str: String = row.get(8)?;
            Ok(NotificationRecord {
                id: row.get(0)?,
                dedup_key: row.get(1)?,
                app_id: row.get(2)?,
                app_name: row.get(3)?,
                title: row.get(4)?,
                body: row.get(5)?,
                received_at: row.get(6)?,
                pinned: row.get::<_, i64>(7)? != 0,
                source: CaptureSource::from_str(&source_str),
            })
        })?;

        rows.collect()
    }

    /// Returns per-app notification counts sorted by most recently active.
    pub fn app_summaries(&self) -> SqlResult<Vec<AppSummary>> {
        let mut stmt = self.conn.prepare(
            "SELECT app_id, MAX(app_name) AS app_name, COUNT(*) AS cnt
             FROM notifications
             GROUP BY app_id
             ORDER BY MAX(received_at) DESC, app_name COLLATE NOCASE ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(AppSummary {
                app_id: row.get(0)?,
                app_name: row.get(1)?,
                count: row.get(2)?,
            })
        })?;
        rows.collect()
    }

    /// Returns `(total_count, pinned_count)`.
    pub fn total_and_pinned_counts(&self) -> SqlResult<(i64, i64)> {
        self.conn.query_row(
            "SELECT COUNT(*), COALESCE(SUM(CASE WHEN pinned = 1 THEN 1 ELSE 0 END), 0) FROM notifications",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
    }

    pub fn set_pinned(&self, id: i64, pinned: bool) -> SqlResult<()> {
        self.conn.execute(
            "UPDATE notifications SET pinned = ?1 WHERE id = ?2",
            params![i64::from(pinned), id],
        )?;
        Ok(())
    }

    pub fn delete_notification(&self, id: i64) -> SqlResult<()> {
        self.conn
            .execute("DELETE FROM notifications WHERE id = ?1", params![id])?;
        Ok(())
    }

    /// Deletes all unpinned notifications, preserving pinned ones.
    pub fn clear_unpinned(&self) -> SqlResult<usize> {
        self.conn
            .execute("DELETE FROM notifications WHERE pinned = 0", [])
    }

    /// Deletes unpinned notifications older than `retention_days`.
    /// When `retention_days == 0`, nothing is deleted.
    pub fn run_retention_cleanup(&self, now_ms: i64, retention_days: u32) -> SqlResult<usize> {
        if retention_days == 0 {
            return Ok(0);
        }
        let max_age_ms = i64::from(retention_days) * 86_400_000;
        let cutoff = now_ms.saturating_sub(max_age_ms);
        self.conn.execute(
            "DELETE FROM notifications WHERE pinned = 0 AND received_at < ?1",
            params![cutoff],
        )
    }

    /// Adds an app to the ignore list and optionally purges its existing unpinned notifications.
    pub fn ignore_app(
        &mut self,
        app_id: &str,
        app_name: &str,
        delete_existing_unpinned: bool,
    ) -> SqlResult<()> {
        let now_ms = current_unix_ms();
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO ignored_apps (app_id, app_name, created_at)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(app_id) DO UPDATE SET app_name = excluded.app_name",
            params![app_id, app_name, now_ms],
        )?;
        if delete_existing_unpinned {
            tx.execute(
                "DELETE FROM notifications WHERE app_id = ?1 AND pinned = 0",
                params![app_id],
            )?;
        }
        tx.commit()
    }

    pub fn unignore_app(&self, app_id: &str) -> SqlResult<()> {
        self.conn
            .execute("DELETE FROM ignored_apps WHERE app_id = ?1", params![app_id])?;
        Ok(())
    }

    pub fn list_ignored_apps(&self) -> SqlResult<Vec<IgnoredApp>> {
        let mut stmt = self.conn.prepare(
            "SELECT app_id, app_name, created_at
             FROM ignored_apps
             ORDER BY app_name COLLATE NOCASE ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(IgnoredApp {
                app_id: row.get(0)?,
                app_name: row.get(1)?,
                created_at: row.get(2)?,
            })
        })?;
        rows.collect()
    }

    pub fn load_settings(&self) -> SqlResult<AppSettings> {
        let mut settings = AppSettings::default();
        if let Some(val) = self.get_setting("retention_days")? {
            if let Ok(days) = val.parse::<u32>() {
                settings.retention_days = days;
            }
        }
        if let Some(val) = self.get_setting("theme")? {
            settings.theme = ThemeMode::from_str(&val);
        }
        if let Some(val) = self.get_setting("accent")? {
            settings.accent = AccentPreset::from_str(&val);
        }
        if let Some(val) = self.get_setting("language")? {
            settings.language = Language::from_str(&val);
        }
        if let Some(val) = self.get_setting("capture_paused")? {
            settings.capture_paused = val == "1" || val.eq_ignore_ascii_case("true");
        }
        if let Some(val) = self.get_setting("prefer_wpndb_fallback")? {
            settings.prefer_wpndb_fallback = val == "1" || val.eq_ignore_ascii_case("true");
        }
        if let Some(val) = self.get_setting("onboarding_seen")? {
            settings.onboarding_seen = val == "1" || val.eq_ignore_ascii_case("true");
        }
        Ok(settings)
    }

    pub fn save_settings(&mut self, settings: &AppSettings) -> SqlResult<()> {
        let tx = self.conn.transaction()?;
        {
            let mut stmt = tx.prepare_cached(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            )?;
            stmt.execute(params![
                "retention_days",
                settings.retention_days.to_string()
            ])?;
            stmt.execute(params!["theme", settings.theme.as_str()])?;
            stmt.execute(params!["accent", settings.accent.as_str()])?;
            stmt.execute(params!["language", settings.language.as_str()])?;
            stmt.execute(params![
                "capture_paused",
                if settings.capture_paused { "1" } else { "0" }
            ])?;
            stmt.execute(params![
                "prefer_wpndb_fallback",
                if settings.prefer_wpndb_fallback {
                    "1"
                } else {
                    "0"
                }
            ])?;
            stmt.execute(params![
                "onboarding_seen",
                if settings.onboarding_seen { "1" } else { "0" }
            ])?;
        }
        tx.commit()
    }

    fn get_setting(&self, key: &str) -> SqlResult<Option<String>> {
        self.conn
            .query_row(
                "SELECT value FROM settings WHERE key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()
    }
}

fn escape_like_pattern(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\\' | '%' | '_' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out
}

pub fn current_unix_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(app_id: &str, app_name: &str, title: &str, body: &str, ts_ms: i64) -> RawNotification {
        RawNotification {
            app_id: app_id.to_string(),
            app_name: app_name.to_string(),
            title: title.to_string(),
            body: body.to_string(),
            received_at: ts_ms,
            source: CaptureSource::WpnDb,
        }
    }

    #[test]
    fn insert_and_dedup_works() {
        let mut store = Store::open_in_memory().unwrap();
        let items = vec![
            sample("app.slack", "Slack", "Ping", "Hello 100%", 1_700_000_000_000),
            sample("app.mail", "Mail", "Invoice", "Attached", 1_700_000_005_000),
        ];
        assert_eq!(store.insert_batch(&items).unwrap(), 2);
        // Re-inserting exact same batch yields 0
        assert_eq!(store.insert_batch(&items).unwrap(), 0);
        // Switching capture source for identical notification still deduplicates
        let mut winrt_dup = items[0].clone();
        winrt_dup.source = CaptureSource::WinRt;
        assert_eq!(store.insert_batch(&[winrt_dup]).unwrap(), 0);
    }

    #[test]
    fn search_and_filtering_works() {
        let mut store = Store::open_in_memory().unwrap();
        store
            .insert_batch(&[
                sample("app.slack", "Slack", "Deploy", "100% done", 1_700_000_001_000),
                sample("app.mail", "Mail", "Meeting", "At 3pm", 1_700_000_002_000),
                sample("app.slack", "Slack", "Reminder", "Standup", 1_700_000_003_000),
            ])
            .unwrap();

        // Literal % search shouldn't act as wildcard
        let hits = store
            .query_notifications(&QueryFilter {
                search: "100%".into(),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].title, "Deploy");

        // App filter
        let slack_hits = store
            .query_notifications(&QueryFilter {
                app_id: Some("app.slack".into()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(slack_hits.len(), 2);
        assert_eq!(slack_hits[0].title, "Reminder");

        let summaries = store.app_summaries().unwrap();
        assert_eq!(summaries.len(), 2);
        assert_eq!(summaries[0].app_id, "app.slack");
        assert_eq!(summaries[0].count, 2);
    }

    #[test]
    fn pin_clear_and_retention_preserve_pinned_items() {
        let mut store = Store::open_in_memory().unwrap();
        let now = 1_700_000_000_000i64;
        let old = now - (40 * 86_400_000);
        let recent = now - (2 * 86_400_000);

        store
            .insert_batch(&[
                sample("app.a", "App A", "Old Pinned", "Keep me", old),
                sample("app.a", "App A", "Old Unpinned", "Expire me", old + 1000),
                sample("app.a", "App A", "Recent", "Stay", recent),
            ])
            .unwrap();

        let all = store.query_notifications(&QueryFilter::default()).unwrap();
        let old_pinned_id = all.iter().find(|n| n.title == "Old Pinned").unwrap().id;
        store.set_pinned(old_pinned_id, true).unwrap();

        let deleted = store.run_retention_cleanup(now, 30).unwrap();
        assert_eq!(deleted, 1);

        let remaining = store.query_notifications(&QueryFilter::default()).unwrap();
        assert_eq!(remaining.len(), 2);
        assert!(remaining.iter().any(|n| n.title == "Old Pinned"));
        assert!(remaining.iter().any(|n| n.title == "Recent"));

        let cleared = store.clear_unpinned().unwrap();
        assert_eq!(cleared, 1);
        let (total, pinned) = store.total_and_pinned_counts().unwrap();
        assert_eq!((total, pinned), (1, 1));
    }

    #[test]
    fn ignore_and_unignore_app_works() {
        let mut store = Store::open_in_memory().unwrap();
        store
            .insert_batch(&[sample("app.noisy", "Noisy", "Ping", "Spam", 1_700_000_001_000)])
            .unwrap();

        store.ignore_app("app.noisy", "Noisy", true).unwrap();
        assert_eq!(store.list_ignored_apps().unwrap().len(), 1);
        assert_eq!(
            store.query_notifications(&QueryFilter::default()).unwrap().len(),
            0
        );

        // Ignored app should not be inserted
        assert_eq!(
            store
                .insert_batch(&[sample("app.noisy", "Noisy", "Ping 2", "More", 1_700_000_002_000)])
                .unwrap(),
            0
        );

        store.unignore_app("app.noisy").unwrap();
        assert_eq!(
            store
                .insert_batch(&[sample("app.noisy", "Noisy", "Ping 3", "Back", 1_700_000_003_000)])
                .unwrap(),
            1
        );
    }

    #[test]
    fn settings_round_trip() {
        let mut store = Store::open_in_memory().unwrap();
        let custom = AppSettings {
            retention_days: 90,
            theme: ThemeMode::Dark,
            accent: AccentPreset::Aurora,
            language: Language::Vietnamese,
            capture_paused: true,
            prefer_wpndb_fallback: true,
            onboarding_seen: true,
        };
        store.save_settings(&custom).unwrap();
        assert_eq!(store.load_settings().unwrap(), custom);
    }
}
