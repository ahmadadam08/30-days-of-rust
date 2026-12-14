use std::collections::{HashMap, HashSet};

/// Counts frequency of whitespace-separated lowercase words using `HashMap::entry`.
pub fn word_frequency(_text: &str) -> HashMap<String, usize> {
    let _hint: Option<HashSet<String>> = None;
    todo!("Day 08: implement word_frequency")
}

/// Removes duplicate URLs while preserving first-seen insertion order.
pub fn deduplicate_urls(_urls: &[&str]) -> Vec<String> {
    todo!("Day 08: implement deduplicate_urls")
}

/// Inverts `doc -> [tags]` into `tag -> [sorted unique docs]`.
pub fn invert_tag_index(_doc_tags: &HashMap<String, Vec<String>>) -> HashMap<String, Vec<String>> {
    todo!("Day 08: implement invert_tag_index")
}

/// Adds all counts from `delta` into `base`.
pub fn merge_counts(_base: &mut HashMap<String, usize>, _delta: &HashMap<String, usize>) {
    todo!("Day 08: implement merge_counts")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_day_08_ready() {
        assert_eq!(env!("CARGO_PKG_NAME"), "day-08");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 08"]
    fn test_word_frequency() {
        let freq = word_frequency("rust cargo rust axum");
        assert_eq!(freq.get("rust"), Some(&2));
        assert_eq!(freq.get("cargo"), Some(&1));
        assert_eq!(freq.get("axum"), Some(&1));
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 08"]
    fn test_deduplicate_urls() {
        let out = deduplicate_urls(&[
            "https://a.com",
            "https://b.com",
            "https://a.com",
            "https://c.com",
        ]);
        assert_eq!(out, vec!["https://a.com", "https://b.com", "https://c.com"]);
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 08"]
    fn test_invert_tag_index() {
        let mut docs = HashMap::new();
        docs.insert(
            String::from("doc2"),
            vec![String::from("rust"), String::from("cli")],
        );
        docs.insert(
            String::from("doc1"),
            vec![String::from("rust"), String::from("api")],
        );
        let inverted = invert_tag_index(&docs);
        assert_eq!(
            inverted.get("rust"),
            Some(&vec![String::from("doc1"), String::from("doc2")])
        );
        assert_eq!(inverted.get("api"), Some(&vec![String::from("doc1")]));
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 08"]
    fn test_merge_counts() {
        let mut base = HashMap::from([(String::from("a"), 2), (String::from("b"), 1)]);
        let delta = HashMap::from([(String::from("a"), 3), (String::from("c"), 4)]);
        merge_counts(&mut base, &delta);
        assert_eq!(base.get("a"), Some(&5));
        assert_eq!(base.get("b"), Some(&1));
        assert_eq!(base.get("c"), Some(&4));
    }
}
