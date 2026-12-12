use sha2::{Digest, Sha256};

/// Where a notification was captured from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureSource {
    WinRt,
    WpnDb,
}

impl CaptureSource {
    pub fn as_str(self) -> &'static str {
        match self {
            CaptureSource::WinRt => "winrt",
            CaptureSource::WpnDb => "wpndb",
        }
    }

    pub fn display_label(self) -> &'static str {
        match self {
            CaptureSource::WinRt => "WinRT",
            CaptureSource::WpnDb => "WPN DB",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "winrt" => CaptureSource::WinRt,
            _ => CaptureSource::WpnDb,
        }
    }
}

/// Live status of the background notification capture pipeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureStatus {
    Active { source: CaptureSource },
    Paused { source: CaptureSource },
    PermissionRequired,
    Unavailable(String),
}

impl CaptureStatus {
    pub fn label(&self) -> String {
        match self {
            CaptureStatus::Active { source } => format!("Active ({})", source.display_label()),
            CaptureStatus::Paused { source } => format!("Paused ({})", source.display_label()),
            CaptureStatus::PermissionRequired => "Permission Required".to_string(),
            CaptureStatus::Unavailable(reason) => format!("Unavailable: {reason}"),
        }
    }
}

/// Application color theme preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Dark,
    Light,
}

impl ThemeMode {
    pub fn as_str(self) -> &'static str {
        match self {
            ThemeMode::System => "system",
            ThemeMode::Dark => "dark",
            ThemeMode::Light => "light",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "dark" => ThemeMode::Dark,
            "light" => ThemeMode::Light,
            _ => ThemeMode::System,
        }
    }
}

/// Color accent theme preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccentPreset {
    Ocean,
    Aurora,
    Emerald,
    Sunset,
}

impl Default for AccentPreset {
    fn default() -> Self {
        Self::Ocean
    }
}

impl AccentPreset {
    pub const ALL: [AccentPreset; 4] = [
        AccentPreset::Ocean,
        AccentPreset::Aurora,
        AccentPreset::Emerald,
        AccentPreset::Sunset,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            AccentPreset::Ocean => "ocean",
            AccentPreset::Aurora => "aurora",
            AccentPreset::Emerald => "emerald",
            AccentPreset::Sunset => "sunset",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "aurora" => AccentPreset::Aurora,
            "emerald" => AccentPreset::Emerald,
            "sunset" => AccentPreset::Sunset,
            _ => AccentPreset::Ocean,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            AccentPreset::Ocean => "Ocean Blue",
            AccentPreset::Aurora => "Aurora Violet",
            AccentPreset::Emerald => "Emerald Mint",
            AccentPreset::Sunset => "Sunset Rose",
        }
    }
}

/// UI language preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Language {
    #[default]
    English,
    Vietnamese,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::English, Language::Vietnamese];

    pub fn as_str(self) -> &'static str {
        match self {
            Language::English => "en",
            Language::Vietnamese => "vi",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "vi" => Language::Vietnamese,
            _ => Language::English,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::Vietnamese => "Tiếng Việt",
        }
    }
}

/// Notification produced by a capture backend prior to persistence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawNotification {
    pub app_id: String,
    pub app_name: String,
    pub title: String,
    pub body: String,
    /// Unix timestamp in milliseconds (UTC).
    pub received_at: i64,
    pub source: CaptureSource,
}

impl RawNotification {
    /// Deterministic SHA-256 deduplication key across capture polls and backends.
    pub fn dedup_key(&self) -> String {
        let mut hasher = Sha256::new();
        let payload = format!(
            "{}|{}|{}|{}",
            self.app_id,
            self.received_at / 1000,
            self.title,
            self.body
        );
        hasher.update(payload.as_bytes());
        let digest = hasher.finalize();
        let mut hex = String::with_capacity(digest.len() * 2);
        for byte in digest {
            use std::fmt::Write;
            let _ = write!(hex, "{byte:02x}");
        }
        hex
    }
}

/// Stored notification record loaded from SQLite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotificationRecord {
    pub id: i64,
    pub dedup_key: String,
    pub app_id: String,
    pub app_name: String,
    pub title: String,
    pub body: String,
    pub received_at: i64,
    pub pinned: bool,
    pub source: CaptureSource,
}

/// Per-application notification summary for the sidebar filter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppSummary {
    pub app_id: String,
    pub app_name: String,
    pub count: i64,
}

/// Application excluded from notification capture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IgnoredApp {
    pub app_id: String,
    pub app_name: String,
    pub created_at: i64,
}

/// Persisted user settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppSettings {
    /// Retention period in days (`0` = keep forever).
    pub retention_days: u32,
    pub theme: ThemeMode,
    pub accent: AccentPreset,
    pub language: Language,
    pub capture_paused: bool,
    pub prefer_wpndb_fallback: bool,
    pub onboarding_seen: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            retention_days: 30,
            theme: ThemeMode::System,
            accent: AccentPreset::Ocean,
            language: Language::English,
            capture_paused: false,
            prefer_wpndb_fallback: false,
            onboarding_seen: false,
        }
    }
}

/// Filter parameters for querying notifications from the store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryFilter {
    pub search: String,
    pub app_id: Option<String>,
    pub pinned_only: bool,
    pub limit: usize,
}

impl Default for QueryFilter {
    fn default() -> Self {
        Self {
            search: String::new(),
            app_id: None,
            pinned_only: false,
            limit: 500,
        }
    }
}
