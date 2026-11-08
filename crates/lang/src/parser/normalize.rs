//! Canonicalizes command names and extracts numeric IDs from the `/test` family.

/// Removes `/`, `_`, `-`, and `.` and lowercases ASCII capitals to form the lookup key.
///
/// # Examples
///
/// ```rust
/// use slash_lang::parser::normalize::normalize_name;
///
/// assert_eq!(normalize_name("/Build-Target"), "buildtarget");
/// ```
pub fn normalize_name(raw: &str) -> String {
    let s = raw.trim_start_matches('/');
    let mut out = String::new();
    for ch in s.chars() {
        if ch == '_' || ch == '-' || ch == '.' || ch == '/' {
            continue;
        }
        if ch.is_ascii_uppercase() {
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

/// Parses the decimal suffix of a case-insensitive `test` command after optional separators.
///
/// Returns `None` for non-test commands, a bare `/test`, or a non-numeric suffix.
///
/// # Examples
///
/// ```rust
/// use slash_lang::parser::normalize::parse_test_id;
///
/// assert_eq!(parse_test_id("/Test-42"), Some(42));
/// assert_eq!(parse_test_id("/build42"), None);
/// ```
pub fn parse_test_id(raw: &str) -> Option<u32> {
    const TEST_PREFIX_LEN: usize = "test".len();
    let s = raw.trim_start_matches('/');
    if !s.to_ascii_lowercase().starts_with("test") {
        return None;
    }
    let tail = s.get(TEST_PREFIX_LEN..)?;
    let digits = tail.trim_start_matches(['-', '_']);
    if digits.is_empty() {
        return None;
    }
    digits.parse::<u32>().ok()
}
