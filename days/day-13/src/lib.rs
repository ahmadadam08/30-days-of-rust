/// Sample record used in functional pipeline exercises.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub title: String,
    pub category: String,
    pub score: u64,
    pub active: bool,
}

/// Returns borrowed titles of all active records in original order.
pub fn active_titles(_records: &[Record]) -> Vec<&str> {
    todo!("Day 13: implement active_titles with iterators")
}

/// Sums scores for records matching `category` (case-insensitive).
pub fn total_score_by_category(_records: &[Record], _category: &str) -> u64 {
    todo!("Day 13: implement total_score_by_category")
}

/// Parses every string into an `i32`, short-circuiting on the first parse error.
pub fn parse_all_valid_ints(_inputs: &[&str]) -> Result<Vec<i32>, std::num::ParseIntError> {
    todo!("Day 13: implement parse_all_valid_ints via collect::<Result<Vec<_>, _>>()")
}

/// Custom iterator yielding `(start, end)` half-open batch ranges over `0..total`.
#[derive(Debug)]
pub struct BatchCounter {
    cursor: usize,
    total: usize,
    batch_size: usize,
}

impl BatchCounter {
    pub fn new(_total: usize, _batch_size: usize) -> Self {
        todo!("Day 13: implement BatchCounter::new")
    }
}

impl Iterator for BatchCounter {
    type Item = (usize, usize);

    fn next(&mut self) -> Option<Self::Item> {
        let _ = (self.cursor, self.total, self.batch_size);
        todo!("Day 13: implement Iterator::next for BatchCounter")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_day_13_ready() {
        assert_eq!(env!("CARGO_PKG_NAME"), "day-13");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 13"]
    fn test_iterator_pipelines() {
        let records = vec![
            Record {
                title: String::from("Tokio Guide"),
                category: String::from("Async"),
                score: 90,
                active: true,
            },
            Record {
                title: String::from("Old Post"),
                category: String::from("async"),
                score: 40,
                active: false,
            },
            Record {
                title: String::from("Axum API"),
                category: String::from("async"),
                score: 85,
                active: true,
            },
        ];
        assert_eq!(active_titles(&records), vec!["Tokio Guide", "Axum API"]);
        assert_eq!(total_score_by_category(&records, "ASYNC"), 215);
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 13"]
    fn test_parse_all_valid_ints() {
        assert_eq!(
            parse_all_valid_ints(&["10", "-2", "7"]),
            Ok(vec![10, -2, 7])
        );
        assert!(parse_all_valid_ints(&["10", "oops", "7"]).is_err());
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 13"]
    fn test_batch_counter() {
        let batches: Vec<(usize, usize)> = BatchCounter::new(10, 4).collect();
        assert_eq!(batches, vec![(0, 4), (4, 8), (8, 10)]);
        assert_eq!(BatchCounter::new(5, 0).next(), None);
    }
}
