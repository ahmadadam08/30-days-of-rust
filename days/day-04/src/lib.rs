/// Returns a zero-copy slice of the first whitespace-delimited token in `s`.
pub fn first_word(_s: &str) -> &str {
    todo!("Day 04: implement first_word returning &str")
}

/// Collapses runs of whitespace into single spaces and trims ends.
pub fn normalize_whitespace(_s: &str) -> String {
    todo!("Day 04: implement normalize_whitespace")
}

/// Replaces every non-empty occurrence of `secret` inside `text` in-place with `"***"`.
pub fn redact_secret_in_place(_text: &mut String, _secret: &str) {
    todo!("Day 04: implement redact_secret_in_place")
}

/// Computes sliding-window sums over `nums` for the given `window` size.
///
/// Returns an empty `Vec` if `window == 0` or `window > nums.len()`.
pub fn slice_window_sums(_nums: &[i32], _window: usize) -> Vec<i32> {
    todo!("Day 04: implement slice_window_sums")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_day_04_ready() {
        assert_eq!(env!("CARGO_PKG_NAME"), "day-04");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 04"]
    fn test_first_word() {
        assert_eq!(first_word("  hello rust world "), "hello");
        assert_eq!(first_word("rustacean"), "rustacean");
        assert_eq!(first_word("   "), "");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 04"]
    fn test_normalize_whitespace() {
        assert_eq!(
            normalize_whitespace(
                "  rust 	  is
  fast  "
            ),
            "rust is fast"
        );
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 04"]
    fn test_redact_secret_in_place() {
        let mut msg = String::from("token=abc123; backup=abc123");
        redact_secret_in_place(&mut msg, "abc123");
        assert_eq!(msg, "token=***; backup=***");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 04"]
    fn test_slice_window_sums() {
        assert_eq!(slice_window_sums(&[1, 2, 3, 4], 2), vec![3, 5, 7]);
        assert_eq!(slice_window_sums(&[1, 2], 3), Vec::<i32>::new());
        assert_eq!(slice_window_sums(&[1, 2], 0), Vec::<i32>::new());
    }
}
