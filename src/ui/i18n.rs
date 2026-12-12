use crate::model::{AccentPreset, CaptureStatus, Language};

pub struct Strings {
    pub lang: Language,

    // Top bar & status
    pub search_hint: &'static str,
    pub settings: &'static str,
    pub back_to_feed: &'static str,
    pub refresh: &'static str,
    pub guide: &'static str,
    pub status_paused: &'static str,
    pub status_permission: &'static str,
    pub status_offline: &'static str,
    pub permission_banner: &'static str,
    pub open_win_settings: &'static str,
    pub use_wpndb_fallback: &'static str,

    // Sidebar
    pub all_notifications: &'static str,
    pub pinned: &'static str,
    pub apps_heading: &'static str,
    pub no_apps_yet: &'static str,

    // Feed & stat cards
    pub today: &'static str,
    pub yesterday: &'static str,
    pub captured_today: &'static str,
    pub all_history: &'static str,
    pub pinned_active_sub: &'static str,
    pub pinned_inactive_sub: &'static str,
    pub clear_filters: &'static str,
    pub empty_filtered_title: &'static str,
    pub empty_filtered_sub: &'static str,
    pub empty_ready_title: &'static str,
    pub empty_ready_sub: &'static str,
    pub open_user_guide: &'static str,
    pub btn_copy: &'static str,
    pub btn_pin: &'static str,
    pub btn_unpin: &'static str,
    pub btn_ignore: &'static str,
    pub btn_delete: &'static str,

    // Toast banners
    pub toast_refreshed: &'static str,
    pub toast_copied: &'static str,
    pub toast_wpndb_switched: &'static str,
    pub toast_restored_app: &'static str,

    // User guide
    pub guide_welcome_title: &'static str,
    pub guide_skip: &'static str,
    pub guide_steps: [&'static str; 4],
    pub guide_back: &'static str,
    pub guide_next: &'static str,
    pub guide_finish: &'static str,
    pub guide_step0_heading: &'static str,
    pub guide_step0_body: &'static str,
    pub guide_tile1_title: &'static str,
    pub guide_tile1_desc: &'static str,
    pub guide_tile2_title: &'static str,
    pub guide_tile2_desc: &'static str,
    pub guide_tile3_title: &'static str,
    pub guide_tile3_desc: &'static str,
    pub guide_unpackaged_note: &'static str,
    pub guide_open_win_settings: &'static str,
    pub guide_step1_heading: &'static str,
    pub guide_step1_sub: &'static str,
    pub guide_tip1a_title: &'static str,
    pub guide_tip1a_body: &'static str,
    pub guide_tip1b_title: &'static str,
    pub guide_tip1b_body: &'static str,
    pub guide_tip1c_title: &'static str,
    pub guide_tip1c_body: &'static str,
    pub guide_step2_heading: &'static str,
    pub guide_step2_sub: &'static str,
    pub guide_tip2a_title: &'static str,
    pub guide_tip2a_body: &'static str,
    pub guide_tip2b_title: &'static str,
    pub guide_tip2b_body: &'static str,
    pub guide_tip2c_title: &'static str,
    pub guide_tip2c_body: &'static str,
    pub guide_step3_heading: &'static str,
    pub guide_step3_body: &'static str,
    pub guide_personalize_title: &'static str,

    // Settings
    pub settings_title: &'static str,
    pub sec_appearance: &'static str,
    pub lbl_language: &'static str,
    pub lbl_mode: &'static str,
    pub mode_system: &'static str,
    pub mode_system_short: &'static str,
    pub mode_dark: &'static str,
    pub mode_light: &'static str,
    pub lbl_accent: &'static str,
    pub sec_retention: &'static str,
    pub retention_desc: &'static str,
    pub retention_days_7: &'static str,
    pub retention_days_14: &'static str,
    pub retention_days_30: &'static str,
    pub retention_days_90: &'static str,
    pub retention_never: &'static str,
    pub retention_pinned_note: &'static str,
    pub btn_run_cleanup: &'static str,
    pub btn_clear_unpinned: &'static str,
    pub btn_confirm_clear: &'static str,
    pub btn_cancel: &'static str,
    pub sec_ignored: &'static str,
    pub no_ignored_apps: &'static str,
    pub btn_restore: &'static str,
    pub sec_diagnostics: &'static str,
    pub diag_msix_yes: &'static str,
    pub diag_msix_no: &'static str,
    pub btn_pause_capture: &'static str,
    pub btn_resume_capture: &'static str,

    // Tray menu
    pub tray_open: &'static str,
    pub tray_quit: &'static str,
}

static EN: Strings = Strings {
    lang: Language::English,
    search_hint: "Search title, message, or app...",
    settings: "Settings",
    back_to_feed: "Back to Feed",
    refresh: "Refresh",
    guide: "Guide",
    status_paused: "Paused",
    status_permission: "Permission",
    status_offline: "Offline",
    permission_banner: "Windows Notification Access is off for this MSIX package.",
    open_win_settings: "Open Windows Notification Settings",
    use_wpndb_fallback: "Use WPN DB Fallback",

    all_notifications: "All Notifications",
    pinned: "Pinned",
    apps_heading: "APPS",
    no_apps_yet: "No apps captured yet",

    today: "Today",
    yesterday: "Yesterday",
    captured_today: "Captured today",
    all_history: "All History",
    pinned_active_sub: "Showing pinned only (click to reset)",
    pinned_inactive_sub: "Click to filter pinned",
    clear_filters: "Clear Filters",
    empty_filtered_title: "No matching notifications",
    empty_filtered_sub: "Try clearing your search or switching apps in the sidebar.",
    empty_ready_title: "Your Notification Vault is ready",
    empty_ready_sub: "New Windows 11 notifications will appear here automatically.",
    open_user_guide: "Open User Guide",
    btn_copy: "Copy",
    btn_pin: "Pin",
    btn_unpin: "Unpin",
    btn_ignore: "Ignore",
    btn_delete: "Delete",

    toast_refreshed: "Refreshed notification feed",
    toast_copied: "Copied notification to clipboard",
    toast_wpndb_switched: "Switched capture to WPN DB fallback",
    toast_restored_app: "Restored app to feed",

    guide_welcome_title: "Welcome to NotiVault",
    guide_skip: "Skip Guide",
    guide_steps: [
        "1. Welcome",
        "2. Search & Pin",
        "3. Filter Noise",
        "4. Style & Tray",
    ],
    guide_back: "<- Back",
    guide_next: "Next ->",
    guide_finish: "Start Using NotiVault",
    guide_step0_heading: "Never lose a Windows 11 notification again",
    guide_step0_body: "NotiVault quietly records incoming Windows 11 toast notifications locally on your PC so you can search, copy, and pin important alerts long after they vanish from Action Center.",
    guide_tile1_title: "Auto-Capture",
    guide_tile1_desc: "Reads notifications automatically without slowing down your desktop.",
    guide_tile2_title: "Color-Coded Apps",
    guide_tile2_desc: "Every app gets its own color badge and count in the left sidebar.",
    guide_tile3_title: "100% Private",
    guide_tile3_desc: "Stored locally in SQLite (%LOCALAPPDATA%\\NotiVault). Zero cloud sync.",
    guide_unpackaged_note: "(Unpackaged WAL-safe snapshot)",
    guide_open_win_settings: "Open Windows Settings",
    guide_step1_heading: "Find, Copy & Pin Important Alerts",
    guide_step1_sub: "Everything in your feed is indexed and ready in one click:",
    guide_tip1a_title: "Instant Search & App Sidebar",
    guide_tip1a_body: "Type in the top search bar to match titles, message text, or app names—or click any app in the left sidebar to focus on just that app.",
    guide_tip1b_title: "One-Click Copy",
    guide_tip1b_body: "Click Copy on any card to copy the full notification title and body straight to your clipboard—handy for 2FA codes, tracking numbers, and links.",
    guide_tip1c_title: "Pin to Keep Forever",
    guide_tip1c_body: "Click Pin to highlight a card in gold. Pinned items are protected and never deleted by automatic retention cleanup or Clear All Unpinned.",
    guide_step2_heading: "Silence Noisy Apps & Auto-Clean History",
    guide_step2_sub: "Keep your notification vault clean and focused on what matters:",
    guide_tip2a_title: "Ignore Noisy Apps",
    guide_tip2a_body: "Click Ignore on any card to exclude that app from future capture and clear its unpinned history. Changed your mind? Restore it anytime in Settings.",
    guide_tip2b_title: "Automatic Retention Policy",
    guide_tip2b_body: "Choose 7, 14, 30, 90 days, or Never in Settings. NotiVault cleans up expired unpinned notifications on startup and hourly.",
    guide_tip2c_title: "Pause Capture Anytime",
    guide_tip2c_body: "Need privacy for a presentation or screen share? Pause and resume capture from Settings or the system tray right-click menu.",
    guide_step3_heading: "Pick Your Colors & Tray Workflow",
    guide_step3_body: "Closing the window (X) hides NotiVault quietly into the Windows 11 system tray (^). Left-click the blue bell icon to reopen, or right-click to Pause or Quit.",
    guide_personalize_title: "Personalize Language, Theme & Accent Color",

    settings_title: "Settings",
    sec_appearance: "Appearance & Language",
    lbl_language: "Language:",
    lbl_mode: "Mode:",
    mode_system: "System (Windows 11)",
    mode_system_short: "System",
    mode_dark: "Dark",
    mode_light: "Light",
    lbl_accent: "Accent:",
    sec_retention: "History Retention",
    retention_desc: "Automatically delete unpinned notifications older than:",
    retention_days_7: "7 days",
    retention_days_14: "14 days",
    retention_days_30: "30 days",
    retention_days_90: "90 days",
    retention_never: "Never",
    retention_pinned_note: "Pinned notifications are always preserved by retention cleanup and Clear All Unpinned.",
    btn_run_cleanup: "Run Cleanup Now",
    btn_clear_unpinned: "Clear All Unpinned",
    btn_confirm_clear: "Confirm Clear Unpinned",
    btn_cancel: "Cancel",
    sec_ignored: "Ignored Apps",
    no_ignored_apps: "No ignored apps. Click \"Ignore\" on any notification card to exclude noisy apps.",
    btn_restore: "Restore",
    sec_diagnostics: "Capture & Diagnostics",
    diag_msix_yes: "MSIX Package Identity: Detected (WinRT UserNotificationListener available)",
    diag_msix_no: "MSIX Package Identity: Unpackaged (using WAL-safe wpndatabase.db snapshot)",
    btn_pause_capture: "Pause Capture",
    btn_resume_capture: "Resume Capture",

    tray_open: "Open NotiVault",
    tray_quit: "Quit",
};

static VI: Strings = Strings {
    lang: Language::Vietnamese,
    search_hint: "Tìm tiêu đề, nội dung hoặc ứng dụng...",
    settings: "Cài đặt",
    back_to_feed: "Quay lại",
    refresh: "Làm mới",
    guide: "Hướng dẫn",
    status_paused: "Tạm dừng",
    status_permission: "Cần quyền",
    status_offline: "Ngoại tuyến",
    permission_banner: "Quyền đọc thông báo Windows đang tắt cho gói MSIX này.",
    open_win_settings: "Mở Cài đặt Thông báo Windows",
    use_wpndb_fallback: "Dùng chế độ WPN DB",

    all_notifications: "Tất cả thông báo",
    pinned: "Đã ghim",
    apps_heading: "ỨNG DỤNG",
    no_apps_yet: "Chưa có ứng dụng nào",

    today: "Hôm nay",
    yesterday: "Hôm qua",
    captured_today: "Nhận hôm nay",
    all_history: "Tổng lịch sử",
    pinned_active_sub: "Đang lọc đã ghim (nhấn để tắt)",
    pinned_inactive_sub: "Nhấn để lọc đã ghim",
    clear_filters: "Xóa bộ lọc",
    empty_filtered_title: "Không có thông báo phù hợp",
    empty_filtered_sub: "Thử xóa từ khóa tìm kiếm hoặc chọn ứng dụng khác ở thanh bên.",
    empty_ready_title: "NotiVault đã sẵn sàng",
    empty_ready_sub: "Thông báo Windows 11 mới sẽ tự động xuất hiện tại đây.",
    open_user_guide: "Mở hướng dẫn",
    btn_copy: "Sao chép",
    btn_pin: "Ghim",
    btn_unpin: "Bỏ ghim",
    btn_ignore: "Ẩn",
    btn_delete: "Xóa",

    toast_refreshed: "Đã làm mới danh sách thông báo",
    toast_copied: "Đã sao chép thông báo vào khay nhớ tạm",
    toast_wpndb_switched: "Đã chuyển sang chế độ đọc WPN DB",
    toast_restored_app: "Đã khôi phục ứng dụng vào danh sách",

    guide_welcome_title: "Chào mừng đến với NotiVault",
    guide_skip: "Bỏ qua",
    guide_steps: [
        "1. Chào mừng",
        "2. Tìm & Ghim",
        "3. Lọc nhiễu",
        "4. Giao diện & Khay",
    ],
    guide_back: "<- Quay lại",
    guide_next: "Tiếp theo ->",
    guide_finish: "Bắt đầu dùng NotiVault",
    guide_step0_heading: "Không bao giờ bỏ lỡ thông báo Windows 11",
    guide_step0_body: "NotiVault âm thầm lưu lại các thông báo toast của Windows 11 ngay trên máy để bạn dễ dàng tìm kiếm, sao chép và ghim những tin quan trọng sau khi chúng biến mất khỏi Action Center.",
    guide_tile1_title: "Tự động lưu",
    guide_tile1_desc: "Ghi nhận thông báo tự động mà không làm chậm máy tính.",
    guide_tile2_title: "Phân màu ứng dụng",
    guide_tile2_desc: "Mỗi ứng dụng có màu riêng và số lượng rõ ràng ở thanh bên.",
    guide_tile3_title: "Riêng tư 100%",
    guide_tile3_desc: "Lưu cục bộ trong SQLite (%LOCALAPPDATA%\\NotiVault). Không đồng bộ đám mây.",
    guide_unpackaged_note: "(Chế độ đọc nhanh WAL an toàn)",
    guide_open_win_settings: "Mở Cài đặt Windows",
    guide_step1_heading: "Tìm kiếm, Sao chép & Ghim thông báo",
    guide_step1_sub: "Mọi thông báo đều được lập chỉ mục và thao tác chỉ với một cú nhấp:",
    guide_tip1a_title: "Tìm nhanh & Lọc theo ứng dụng",
    guide_tip1a_body: "Nhập vào ô tìm kiếm phía trên để tìm theo tiêu đề, nội dung hoặc tên ứng dụng—hoặc nhấn vào ứng dụng ở thanh bên trái để lọc riêng.",
    guide_tip1b_title: "Sao chép một chạm",
    guide_tip1b_body: "Nhấn Sao chép trên thẻ để chép toàn bộ tiêu đề và nội dung—rất tiện cho mã OTP, mã vận đơn hoặc đường dẫn.",
    guide_tip1c_title: "Ghim để giữ vĩnh viễn",
    guide_tip1c_body: "Nhấn Ghim để đánh dấu vàng nổi bật. Thông báo đã ghim được bảo vệ và không bị xóa khi tự động dọn dẹp.",
    guide_step2_heading: "Chặn thông báo rác & Tự động dọn dẹp",
    guide_step2_sub: "Giữ lịch sử thông báo luôn gọn gàng và tập trung:",
    guide_tip2a_title: "Ẩn ứng dụng gây phiền",
    guide_tip2a_body: "Nhấn Ẩn trên thẻ thông báo để ngừng lưu từ ứng dụng đó và xóa các mục chưa ghim. Bạn có thể khôi phục bất cứ lúc nào trong Cài đặt.",
    guide_tip2b_title: "Tự động xóa lịch sử cũ",
    guide_tip2b_body: "Chọn 7, 14, 30, 90 ngày hoặc Không giới hạn trong Cài đặt. NotiVault tự dọn các mục hết hạn chưa ghim khi mở và mỗi giờ.",
    guide_tip2c_title: "Tạm dừng bất cứ lúc nào",
    guide_tip2c_body: "Cần riêng tư khi thuyết trình hoặc chia sẻ màn hình? Tạm dừng và tiếp tục thu thập ngay trong Cài đặt hoặc menu chuột phải khay hệ thống.",
    guide_step3_heading: "Chọn màu sắc & Khay hệ thống",
    guide_step3_body: "Đóng cửa sổ (X) sẽ thu gọn NotiVault xuống khay hệ thống Windows 11 (^). Nhấp trái biểu tượng chuông xanh để mở lại, hoặc nhấp phải để Tạm dừng / Thoát.",
    guide_personalize_title: "Tùy chỉnh Ngôn ngữ, Giao diện & Màu nhấn",

    settings_title: "Cài đặt",
    sec_appearance: "Giao diện & Ngôn ngữ",
    lbl_language: "Ngôn ngữ:",
    lbl_mode: "Chế độ:",
    mode_system: "Hệ thống (Windows 11)",
    mode_system_short: "Hệ thống",
    mode_dark: "Tối",
    mode_light: "Sáng",
    lbl_accent: "Màu nhấn:",
    sec_retention: "Lưu trữ lịch sử",
    retention_desc: "Tự động xóa thông báo chưa ghim cũ hơn:",
    retention_days_7: "7 ngày",
    retention_days_14: "14 ngày",
    retention_days_30: "30 ngày",
    retention_days_90: "90 ngày",
    retention_never: "Không giới hạn",
    retention_pinned_note: "Thông báo đã ghim luôn được giữ lại khi dọn dẹp tự động hoặc Xóa tất cả chưa ghim.",
    btn_run_cleanup: "Dọn dẹp ngay",
    btn_clear_unpinned: "Xóa tất cả chưa ghim",
    btn_confirm_clear: "Xác nhận xóa",
    btn_cancel: "Hủy",
    sec_ignored: "Ứng dụng bị ẩn",
    no_ignored_apps: "Chưa có ứng dụng nào bị ẩn. Nhấn \"Ẩn\" trên thẻ thông báo để loại trừ ứng dụng gây phiền.",
    btn_restore: "Khôi phục",
    sec_diagnostics: "Thu thập & Chẩn đoán",
    diag_msix_yes: "Định danh gói MSIX: Đã phát hiện (dùng WinRT UserNotificationListener)",
    diag_msix_no: "Định danh gói MSIX: Chạy trực tiếp (đọc snapshot wpndatabase.db an toàn)",
    btn_pause_capture: "Tạm dừng thu thập",
    btn_resume_capture: "Tiếp tục thu thập",

    tray_open: "Mở NotiVault",
    tray_quit: "Thoát",
};

pub fn tr(lang: Language) -> &'static Strings {
    match lang {
        Language::English => &EN,
        Language::Vietnamese => &VI,
    }
}

impl Strings {
    pub fn accent_label(&self, preset: AccentPreset) -> &'static str {
        match (self.lang, preset) {
            (Language::English, _) => preset.label(),
            (Language::Vietnamese, AccentPreset::Ocean) => "Xanh Đại Dương",
            (Language::Vietnamese, AccentPreset::Aurora) => "Tím Cực Quang",
            (Language::Vietnamese, AccentPreset::Emerald) => "Xanh Ngọc Lục",
            (Language::Vietnamese, AccentPreset::Sunset) => "Hồng Hoàng Hôn",
        }
    }

    pub fn across_apps(&self, count: usize) -> String {
        match self.lang {
            Language::English => format!("Across {count} app(s)"),
            Language::Vietnamese => format!("Từ {count} ứng dụng"),
        }
    }

    pub fn showing_matching(&self, count: usize) -> String {
        match self.lang {
            Language::English => format!("Showing {count} matching notification(s)"),
            Language::Vietnamese => format!("Đang hiển thị {count} thông báo phù hợp"),
        }
    }

    pub fn step_of_4(&self, step_1_based: usize) -> String {
        match self.lang {
            Language::English => format!("Quick Start Guide — Step {step_1_based} of 4"),
            Language::Vietnamese => format!("Hướng dẫn nhanh — Bước {step_1_based} / 4"),
        }
    }

    pub fn cleanup_removed(&self, deleted: usize) -> String {
        match self.lang {
            Language::English => format!("Cleanup removed {deleted} expired item(s)"),
            Language::Vietnamese => format!("Đã dọn {deleted} thông báo hết hạn"),
        }
    }

    pub fn cleared_unpinned(&self, deleted: usize) -> String {
        match self.lang {
            Language::English => format!("Cleared {deleted} unpinned item(s)"),
            Language::Vietnamese => format!("Đã xóa {deleted} thông báo chưa ghim"),
        }
    }

    pub fn ignored_app_toast(&self, app_name: &str) -> String {
        match self.lang {
            Language::English => format!("Ignored {app_name}"),
            Language::Vietnamese => format!("Đã ẩn thông báo từ {app_name}"),
        }
    }

    pub fn clipboard_error(&self, err: &str) -> String {
        match self.lang {
            Language::English => format!("Clipboard error: {err}"),
            Language::Vietnamese => format!("Lỗi khay nhớ tạm: {err}"),
        }
    }

    pub fn stored_notifications_line(&self, total: i64, pinned: i64) -> String {
        match self.lang {
            Language::English => format!("Stored Notifications: {total} ({pinned} pinned)"),
            Language::Vietnamese => format!("Thông báo đã lưu: {total} ({pinned} đã ghim)"),
        }
    }

    pub fn sqlite_store_line(&self, path: &str) -> String {
        match self.lang {
            Language::English => format!("SQLite Store: {path}"),
            Language::Vietnamese => format!("Kho lưu trữ SQLite: {path}"),
        }
    }

    pub fn status_line(&self, status: &CaptureStatus) -> String {
        match self.lang {
            Language::English => format!("Status: {}", self.status_label(status)),
            Language::Vietnamese => format!("Trạng thái: {}", self.status_label(status)),
        }
    }

    pub fn status_label(&self, status: &CaptureStatus) -> String {
        match (self.lang, status) {
            (Language::English, _) => status.label(),
            (Language::Vietnamese, CaptureStatus::Active { source }) => {
                format!("Đang chạy ({})", source.display_label())
            }
            (Language::Vietnamese, CaptureStatus::Paused { source }) => {
                format!("Tạm dừng ({})", source.display_label())
            }
            (Language::Vietnamese, CaptureStatus::PermissionRequired) => "Cần cấp quyền".to_string(),
            (Language::Vietnamese, CaptureStatus::Unavailable(reason)) => {
                format!("Không khả dụng: {reason}")
            }
        }
    }

    pub fn guide_engine_banner(&self, status: &CaptureStatus) -> String {
        match (self.lang, status) {
            (Language::English, CaptureStatus::Active { source }) => {
                format!("Capture Engine Active: {} mode", source.display_label())
            }
            (Language::English, CaptureStatus::Paused { source }) => {
                format!("Capture Paused ({} mode)", source.display_label())
            }
            (Language::English, CaptureStatus::PermissionRequired) => {
                "Windows Notification permission is required for MSIX WinRT mode.".to_string()
            }
            (Language::English, CaptureStatus::Unavailable(reason)) => {
                format!("Unavailable: {reason}")
            }
            (Language::Vietnamese, CaptureStatus::Active { source }) => {
                format!("Bộ thu thập đang hoạt động: chế độ {}", source.display_label())
            }
            (Language::Vietnamese, CaptureStatus::Paused { source }) => {
                format!("Đang tạm dừng thu thập (chế độ {})", source.display_label())
            }
            (Language::Vietnamese, CaptureStatus::PermissionRequired) => {
                "Cần cấp quyền thông báo Windows cho chế độ MSIX WinRT.".to_string()
            }
            (Language::Vietnamese, CaptureStatus::Unavailable(reason)) => {
                format!("Không khả dụng: {reason}")
            }
        }
    }

    pub fn tray_capture_line(&self, status_label: &str) -> String {
        match self.lang {
            Language::English => format!("Capture: {status_label}"),
            Language::Vietnamese => format!("Thu thập: {status_label}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::CaptureSource;

    #[test]
    fn translations_provide_non_empty_english_and_vietnamese_strings() {
        for lang in Language::ALL {
            let s = tr(lang);
            assert!(!s.settings_title.is_empty());
            assert!(!s.all_notifications.is_empty());
            assert!(!s.tray_open.is_empty());
            assert!(!s.across_apps(3).is_empty());
            assert!(!s.showing_matching(5).is_empty());
            assert!(!s.step_of_4(1).is_empty());
            assert!(!s
                .status_label(&CaptureStatus::Active {
                    source: CaptureSource::WpnDb
                })
                .is_empty());
        }
        assert_eq!(tr(Language::Vietnamese).today, "Hôm nay");
    }
}
