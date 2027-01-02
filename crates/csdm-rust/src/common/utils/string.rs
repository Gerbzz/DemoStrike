// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/string/is-empty-string.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/string/path-contains-invalid-csgo-chars.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/string/string-contains-only-basic-latin-chars.ts

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/string/is-empty-string.ts
pub fn is_blank_string(value: &str) -> bool {
    !value.chars().any(|ch| !ch.is_whitespace())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/string/path-contains-invalid-csgo-chars.ts
/// If a path contains unsupported CS:GO chars (`&`, `;`, `@`, `^`), playback will not start and
/// the game will be stuck on the home screen. CS2 is not affected by this issue.
pub fn path_contains_invalid_csgo_chars(path: &str) -> bool {
    path.chars().any(|ch| matches!(ch, '&' | ';' | '@' | '^'))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/string/string-contains-only-basic-latin-chars.ts
pub fn string_contains_only_basic_latin_chars(s: &str) -> bool {
    s.is_ascii()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_string_checks() {
        assert!(is_blank_string(""));
        assert!(is_blank_string("   \t\r\n  "));
        assert!(!is_blank_string("a"));
        assert!(!is_blank_string("  hello  "));
    }

    #[test]
    fn invalid_csgo_path_chars() {
        assert!(!path_contains_invalid_csgo_chars(
            "C:/Program Files/Steam/demos/match_01.dem"
        ));
        assert!(path_contains_invalid_csgo_chars("C:/demos/a&b.dem"));
        assert!(path_contains_invalid_csgo_chars("C:/demos/a;b.dem"));
        assert!(path_contains_invalid_csgo_chars("C:/demos/a@b.dem"));
        assert!(path_contains_invalid_csgo_chars("C:/demos/a^b.dem"));
    }

    #[test]
    fn basic_latin_chars_check() {
        assert!(string_contains_only_basic_latin_chars(""));
        assert!(string_contains_only_basic_latin_chars("Hello_123 !~?\x00\x7F"));
        assert!(!string_contains_only_basic_latin_chars("café"));
        assert!(!string_contains_only_basic_latin_chars("デモ"));
    }
}
