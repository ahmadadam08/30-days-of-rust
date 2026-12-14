use anyhow::Result;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

/// One sales row deserialized from CSV.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct SaleRecord {
    pub order_id: u64,
    pub category: String,
    pub quantity: u64,
    pub unit_price: f64,
}

/// Aggregated revenue summary per category.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CategorySummary {
    pub category: String,
    pub total_units: u64,
    pub total_revenue: f64,
}

/// Parses CSV text into a vector of `SaleRecord`.
pub fn parse_sales_csv(_raw: &str) -> Result<Vec<SaleRecord>> {
    let _ = csv::Reader::from_reader(&[][..]);
    todo!("Day 17: implement parse_sales_csv using csv::Reader")
}

/// Aggregates total units and revenue per category in parallel with `rayon`, sorted by category.
pub fn aggregate_sales_parallel(_records: &[SaleRecord]) -> Vec<CategorySummary> {
    let _ = [0_i32].par_iter();
    todo!("Day 17: implement aggregate_sales_parallel using rayon")
}

/// Serializes category summaries into CSV text.
pub fn write_summary_csv(_summaries: &[CategorySummary]) -> Result<String> {
    todo!("Day 17: implement write_summary_csv using csv::Writer")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_day_17_ready() {
        assert_eq!(env!("CARGO_PKG_NAME"), "day-17");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 17"]
    fn test_parse_and_aggregate_sales_parallel() {
        let raw = include_str!("../fixtures/sales.csv");
        let records = parse_sales_csv(raw).expect("valid csv");
        assert_eq!(records.len(), 6);

        let summaries = aggregate_sales_parallel(&records);
        assert_eq!(summaries.len(), 3);
        assert_eq!(summaries[0].category, "books");
        assert_eq!(summaries[0].total_units, 5);
        assert!((summaries[0].total_revenue - 135.0).abs() < 1e-6);
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 17"]
    fn test_write_summary_csv() {
        let summaries = vec![CategorySummary {
            category: String::from("books"),
            total_units: 5,
            total_revenue: 135.0,
        }];
        let out = write_summary_csv(&summaries).expect("csv output");
        assert!(out.contains("category,total_units,total_revenue"));
        assert!(out.contains("books,5,135"));
    }
}
