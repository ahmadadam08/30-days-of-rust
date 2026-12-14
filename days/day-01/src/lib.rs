/// Converts Celsius temperature to Fahrenheit.
///
/// Formula: `(c * 9.0 / 5.0) + 32.0`.
pub fn celsius_to_fahrenheit(_c: f64) -> f64 {
    todo!("Day 01: implement celsius_to_fahrenheit")
}

/// Maps a 0..=100 numeric score to a letter grade.
///
/// Returns `"Invalid"` for scores above `100`.
pub fn parse_grade(_score: u8) -> &'static str {
    todo!("Day 01: implement parse_grade")
}

/// Computes `(total, average)` from a fixed 4-element score array.
pub fn summarize_scores(_scores: &[u32; 4]) -> (u32, f64) {
    todo!("Day 01: implement summarize_scores")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_day_01_ready() {
        assert_eq!(env!("CARGO_PKG_NAME"), "day-01");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 01"]
    fn test_celsius_to_fahrenheit() {
        assert!((celsius_to_fahrenheit(0.0) - 32.0).abs() < f64::EPSILON);
        assert!((celsius_to_fahrenheit(100.0) - 212.0).abs() < f64::EPSILON);
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 01"]
    fn test_parse_grade() {
        assert_eq!(parse_grade(95), "A");
        assert_eq!(parse_grade(82), "B");
        assert_eq!(parse_grade(70), "C");
        assert_eq!(parse_grade(65), "D");
        assert_eq!(parse_grade(40), "E");
        assert_eq!(parse_grade(105), "Invalid");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 01"]
    fn test_summarize_scores() {
        let (total, avg) = summarize_scores(&[80, 90, 70, 100]);
        assert_eq!(total, 340);
        assert!((avg - 85.0).abs() < f64::EPSILON);
    }
}
