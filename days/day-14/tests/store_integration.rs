use day_14::{InMemoryStore, format_store_report};

#[test]
fn smoke_integration_test_compiles() {
    let store = InMemoryStore::new();
    assert!(store.all().is_empty());
}

#[test]
#[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 14"]
fn integration_insert_filter_and_export() {
    let mut store = InMemoryStore::new();
    store.insert(
        "Ownership",
        vec![String::from("rust"), String::from("core")],
    );
    store.insert("Axum", vec![String::from("rust"), String::from("web")]);

    let web_items = store.find_by_tag("web");
    assert_eq!(web_items.len(), 1);
    assert_eq!(web_items[0].title, "Axum");

    let report = format_store_report(store.all());
    assert!(report.contains("Ownership"));
    assert!(report.contains("Axum"));
}
