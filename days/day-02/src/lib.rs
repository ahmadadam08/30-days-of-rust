/// Classifies an HTTP status code into its standard category label.
pub fn classify_http_status(_code: u16) -> &'static str {
    todo!("Day 02: implement classify_http_status using match ranges")
}

/// Builds FizzBuzz output strings for `1..=n`.
pub fn fizzbuzz_range(_n: u32) -> Vec<String> {
    todo!("Day 02: implement fizzbuzz_range")
}

/// Finds the smallest positive multiple of `factor` that is strictly greater than `min`.
///
/// Returns `None` if `factor == 0`.
pub fn first_multiple_above(_min: u32, _factor: u32) -> Option<u32> {
    todo!("Day 02: implement first_multiple_above using loop")
}

/// Computes `(min, max, sum)` for a non-empty slice of integers.
pub fn compute_stats(_nums: &[i32]) -> Option<(i32, i32, i64)> {
    todo!("Day 02: implement compute_stats")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_day_02_ready() {
        assert_eq!(env!("CARGO_PKG_NAME"), "day-02");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 02"]
    fn test_classify_http_status() {
        assert_eq!(classify_http_status(200), "Success");
        assert_eq!(classify_http_status(301), "Redirect");
        assert_eq!(classify_http_status(404), "Client Error");
        assert_eq!(classify_http_status(503), "Server Error");
        assert_eq!(classify_http_status(100), "Unknown");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 02"]
    fn test_fizzbuzz_range() {
        assert_eq!(fizzbuzz_range(5), vec!["1", "2", "Fizz", "4", "Buzz"]);
        assert_eq!(
            fizzbuzz_range(15).last().map(String::as_str),
            Some("FizzBuzz")
        );
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 02"]
    fn test_first_multiple_above() {
        assert_eq!(first_multiple_above(10, 4), Some(12));
        assert_eq!(first_multiple_above(12, 4), Some(16));
        assert_eq!(first_multiple_above(10, 0), None);
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 02"]
    fn test_compute_stats() {
        assert_eq!(compute_stats(&[]), None);
        assert_eq!(compute_stats(&[4, -2, 10, 3]), Some((-2, 10, 15)));
    }
}
