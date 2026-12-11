use quick_xml::events::Event;
use quick_xml::Reader;

/// Number of 100-nanosecond intervals between 1601-01-01 and 1970-01-01 UTC.
const WINDOWS_EPOCH_DIFF_100NS: i64 = 116_444_736_000_000_000;

/// Converts a Windows FILETIME / WinRT `DateTime.UniversalTime` (100-ns ticks since 1601-01-01Z)
/// into Unix epoch milliseconds (UTC).
pub fn filetime_to_unix_ms(filetime_100ns: i64) -> i64 {
    if filetime_100ns <= WINDOWS_EPOCH_DIFF_100NS {
        return 0;
    }
    (filetime_100ns - WINDOWS_EPOCH_DIFF_100NS) / 10_000
}

/// Extracts `(title, body)` from a Windows toast XML payload.
///
/// The first non-empty non-attribution `<text>` element becomes `title` and any remaining
/// non-empty non-attribution `<text>` elements are joined with newlines into `body`.
/// If XML parsing fails or yields no `<text>` elements, falls back to stripping tags safely.
pub fn parse_toast_xml(xml: &str) -> (String, String) {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);

    let mut texts: Vec<String> = Vec::new();
    let mut attribution_texts: Vec<String> = Vec::new();
    let mut in_text_tag = false;
    let mut is_attribution = false;
    let mut current = String::new();
    let mut parse_failed = false;

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => {
                if e.local_name().as_ref() == b"text" {
                    in_text_tag = true;
                    current.clear();
                    is_attribution = e.attributes().flatten().any(|attr| {
                        attr.key.local_name().as_ref() == b"placement"
                            && attr
                                .unescape_value()
                                .map(|v| v.eq_ignore_ascii_case("attribution"))
                                .unwrap_or(false)
                    });
                }
            }
            Ok(Event::End(ref e)) => {
                if e.local_name().as_ref() == b"text" && in_text_tag {
                    let cleaned = current.trim().to_string();
                    if !cleaned.is_empty() {
                        if is_attribution {
                            attribution_texts.push(cleaned);
                        } else {
                            texts.push(cleaned);
                        }
                    }
                    in_text_tag = false;
                    is_attribution = false;
                    current.clear();
                }
            }
            Ok(Event::Text(e)) if in_text_tag => match e.unescape() {
                Ok(t) => current.push_str(&t),
                Err(_) => {
                    parse_failed = true;
                    break;
                }
            },
            Ok(Event::CData(e)) if in_text_tag => {
                current.push_str(&String::from_utf8_lossy(e.as_ref()));
            }
            Ok(Event::Eof) => break,
            Err(_) => {
                parse_failed = true;
                break;
            }
            _ => {}
        }
    }

    if texts.is_empty() && !attribution_texts.is_empty() && !parse_failed {
        texts.extend(attribution_texts);
    }

    if !parse_failed && !texts.is_empty() {
        let mut iter = texts.into_iter();
        let title = iter.next().unwrap_or_default();
        let body = iter.collect::<Vec<_>>().join("\n");
        return (title, body);
    }

    let stripped = strip_xml_tags(xml);
    if stripped.is_empty() {
        (String::new(), String::new())
    } else {
        (String::new(), stripped)
    }
}

fn strip_xml_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => {
                in_tag = true;
                if !out.ends_with(' ') && !out.is_empty() {
                    out.push(' ');
                }
            }
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Converts a Windows AUMID or executable path into a readable app display name fallback.
pub fn clean_aumid_display_name(aumid: &str) -> String {
    let trimmed = aumid.trim();
    if trimmed.is_empty() {
        return "Unknown App".to_string();
    }

    // Executable path (e.g. C:\Program Files\Slack\slack.exe or {GUID}\app.exe)
    if trimmed.contains('\\') || trimmed.contains('/') {
        if let Some(file_name) = trimmed.rsplit(['\\', '/']).next() {
            let stem = file_name
                .strip_suffix(".exe")
                .or_else(|| file_name.strip_suffix(".EXE"))
                .unwrap_or(file_name)
                .trim();
            if !stem.is_empty() {
                return title_case_if_lowercase(stem);
            }
        }
    }

    // UWP AUMID (e.g. Microsoft.ScreenSketch_8wekyb3d8bbwe!App)
    let before_bang = trimmed.split('!').next().unwrap_or(trimmed);
    let before_pkg_hash = before_bang.split('_').next().unwrap_or(before_bang);
    let segment = before_pkg_hash
        .split('.')
        .next_back()
        .unwrap_or(before_pkg_hash)
        .trim();

    if segment.is_empty() {
        trimmed.to_string()
    } else {
        title_case_if_lowercase(segment)
    }
}

fn title_case_if_lowercase(s: &str) -> String {
    if s.chars().any(|c| c.is_uppercase()) {
        return s.to_string();
    }
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_standard_toast_xml() {
        let xml = r#"
        <toast>
          <visual>
            <binding template="ToastGeneric">
              <text>New Message</text>
              <text>Alice: Hey, are you free?</text>
              <text>Tap to reply</text>
            </binding>
          </visual>
        </toast>"#;

        let (title, body) = parse_toast_xml(xml);
        assert_eq!(title, "New Message");
        assert_eq!(body, "Alice: Hey, are you free?\nTap to reply");
    }

    #[test]
    fn unescapes_xml_entities_and_skips_attribution() {
        let xml = r#"
        <toast>
          <visual>
            <binding template="ToastGeneric">
              <text>Build &amp; Deploy &quot;OK&quot;</text>
              <text>Exit code &lt;0&gt;</text>
              <text placement="attribution">PowerShell</text>
            </binding>
          </visual>
        </toast>"#;

        let (title, body) = parse_toast_xml(xml);
        assert_eq!(title, "Build & Deploy \"OK\"");
        assert_eq!(body, "Exit code <0>");
    }

    #[test]
    fn parses_title_only_and_empty_toast() {
        let (title, body) = parse_toast_xml(r#"<toast><visual><binding><text>Done</text></binding></visual></toast>"#);
        assert_eq!(title, "Done");
        assert_eq!(body, "");

        let (empty_title, empty_body) = parse_toast_xml(r#"<toast><visual><binding/></visual></toast>"#);
        assert_eq!(empty_title, "");
        assert_eq!(empty_body, "");
    }

    #[test]
    fn malformed_xml_falls_back_without_panic() {
        let (title, body) = parse_toast_xml("<toast><broken>Fallback text</toast>");
        assert_eq!(title, "");
        assert_eq!(body, "Fallback text");
    }

    #[test]
    fn converts_filetime_to_unix_ms() {
        // 2026-01-01T00:00:00Z = 1767225600 seconds since Unix epoch
        // = 1_767_225_600_000 ms
        let unix_secs: i64 = 1_767_225_600;
        let filetime = unix_secs * 10_000_000 + WINDOWS_EPOCH_DIFF_100NS;
        assert_eq!(filetime_to_unix_ms(filetime), unix_secs * 1000);
        assert_eq!(filetime_to_unix_ms(0), 0);
    }

    #[test]
    fn cleans_aumid_display_names() {
        assert_eq!(
            clean_aumid_display_name("Microsoft.ScreenSketch_8wekyb3d8bbwe!App"),
            "ScreenSketch"
        );
        assert_eq!(
            clean_aumid_display_name("Microsoft.Windows.Explorer"),
            "Explorer"
        );
        assert_eq!(
            clean_aumid_display_name(r"C:\Program Files\Slack\slack.exe"),
            "Slack"
        );
    }
}
