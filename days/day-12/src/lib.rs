/// Returns the longer of two string slices (`x` on tie).
pub fn longest_str<'a>(_x: &'a str, _y: &'a str) -> &'a str {
    todo!("Day 12: implement longest_str")
}

/// Zero-copy view over a borrowed text slice.
#[derive(Debug, PartialEq, Eq)]
pub struct TextWindow<'a> {
    pub content: &'a str,
}

impl<'a> TextWindow<'a> {
    /// Creates a trimmed `TextWindow` borrowing from `raw`.
    pub fn new(_raw: &'a str) -> Self {
        todo!("Day 12: implement TextWindow::new")
    }

    /// Returns a prefix slice up to `max_chars` characters (UTF-8 safe).
    pub fn preview(&self, _max_chars: usize) -> &'a str {
        todo!("Day 12: implement TextWindow::preview")
    }
}

/// Finds a case-insensitive HTTP header line `Key: Value` and borrows its value slice.
pub fn extract_header_value<'a>(_headers: &'a str, _key: &str) -> Option<&'a str> {
    todo!("Day 12: implement extract_header_value")
}

/// Zero-copy extractor for `<tag>inner</tag>`.
pub fn find_first_tag_inner<'a>(_html: &'a str, _tag: &str) -> Option<&'a str> {
    todo!("Day 12: implement find_first_tag_inner")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_day_12_ready() {
        assert_eq!(env!("CARGO_PKG_NAME"), "day-12");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 12"]
    fn test_longest_str() {
        assert_eq!(longest_str("rust", "go"), "rust");
        assert_eq!(longest_str("abc", "xyz"), "abc");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 12"]
    fn test_text_window_preview() {
        let win = TextWindow::new("  Rustacean Indonesia  ");
        assert_eq!(win.content, "Rustacean Indonesia");
        assert_eq!(win.preview(4), "Rust");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 12"]
    fn test_extract_header_value_independent_key_lifetime() {
        let headers = "Content-Type: application/json
X-Rate-Limit: 100
";
        let val = {
            let key = String::from("content-type");
            extract_header_value(headers, &key)
        };
        assert_eq!(val, Some("application/json"));
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 12"]
    fn test_find_first_tag_inner() {
        let html = "<html><title>30 Days of Rust</title><body>Hi</body></html>";
        assert_eq!(find_first_tag_inner(html, "title"), Some("30 Days of Rust"));
        assert_eq!(find_first_tag_inner(html, "h1"), None);
    }
}
