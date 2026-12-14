/// Generic item metric used in export/filter exercises.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetricItem {
    pub name: String,
    pub value: u64,
}

impl From<(&str, u64)> for MetricItem {
    fn from(_pair: (&str, u64)) -> Self {
        todo!("Day 11: implement From<(&str, u64)> for MetricItem")
    }
}

/// Trait for formatting domain values into text lines.
pub trait Exporter<T> {
    fn export_one(&self, item: &T) -> String;
}

/// Trait for filtering domain items.
pub trait Filter<T> {
    fn matches(&self, item: &T) -> bool;
}

/// Exports `MetricItem` as `name,value`.
#[derive(Debug, Default)]
pub struct CsvExporter;

impl Exporter<MetricItem> for CsvExporter {
    fn export_one(&self, _item: &MetricItem) -> String {
        todo!("Day 11: implement CsvExporter")
    }
}

/// Exports `MetricItem` as `{"name":"...","value":...}`.
#[derive(Debug, Default)]
pub struct JsonLineExporter;

impl Exporter<MetricItem> for JsonLineExporter {
    fn export_one(&self, _item: &MetricItem) -> String {
        todo!("Day 11: implement JsonLineExporter")
    }
}

/// Filters items whose value is at least `min_value`.
#[derive(Debug)]
pub struct MinValueFilter {
    pub min_value: u64,
}

impl Filter<MetricItem> for MinValueFilter {
    fn matches(&self, _item: &MetricItem) -> bool {
        todo!("Day 11: implement MinValueFilter")
    }
}

/// Filters a slice of items using static dispatch generic trait bound.
pub fn filter_items<'a, T, F: Filter<T>>(_items: &'a [T], _filter: &F) -> Vec<&'a T> {
    todo!("Day 11: implement filter_items")
}

/// Exports all items using dynamic dispatch (`&dyn Exporter<T>`).
pub fn export_all<T>(_items: &[T], _exporter: &dyn Exporter<T>) -> Vec<String> {
    todo!("Day 11: implement export_all")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_day_11_ready() {
        assert_eq!(env!("CARGO_PKG_NAME"), "day-11");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 11"]
    fn test_from_and_exporters() {
        let items = vec![
            MetricItem::from(("pages", 12)),
            MetricItem::from(("errors", 1)),
        ];
        assert_eq!(
            export_all(&items, &CsvExporter),
            vec!["pages,12", "errors,1"]
        );
        assert_eq!(
            export_all(&items, &JsonLineExporter),
            vec![
                r#"{"name":"pages","value":12}"#,
                r#"{"name":"errors","value":1}"#,
            ]
        );
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 11"]
    fn test_generic_filter_items() {
        let items = vec![
            MetricItem::from(("a", 5)),
            MetricItem::from(("b", 20)),
            MetricItem::from(("c", 15)),
        ];
        let filter = MinValueFilter { min_value: 10 };
        let kept = filter_items(&items, &filter);
        assert_eq!(kept.len(), 2);
        assert_eq!(kept[0].name, "b");
        assert_eq!(kept[1].name, "c");
    }
}
