pub fn normalize_name(raw: &str) -> String {
    let s = raw.trim_start_matches('/');
    let mut out = String::new();
    let mut prev_lower = false;
    for ch in s.chars() {
        if ch == '_' || ch == '-' || ch == '.' {
            prev_lower = false;
            continue;
        }
        if ch.is_ascii_uppercase() {
            if prev_lower {
                // boundary in camelCase
            }
            out.push(ch.to_ascii_lowercase());
            prev_lower = false;
        } else {
            out.push(ch);
            prev_lower = ch.is_ascii_lowercase();
        }
    }
    out
}

pub fn parse_test_id(raw: &str) -> Option<u32> {
    let s = raw.trim_start_matches('/');
    if !s.to_ascii_lowercase().starts_with("test") {
        return None;
    }
    let tail = &s[4..];
    let digits = tail.trim_start_matches(|c: char| c == '-' || c == '_');
    if digits.is_empty() {
        return None;
    }
    digits.parse::<u32>().ok()
}
