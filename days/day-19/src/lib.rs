use std::sync::Arc;
use tokio::sync::Semaphore;

/// Spawns async tasks to double each input value and returns the collected results.
pub async fn run_concurrent_tasks(_inputs: Vec<u64>) -> Vec<u64> {
    todo!("Day 19: implement run_concurrent_tasks with tokio::spawn")
}

/// Sleeps for `delay_ms` bounded by `timeout_ms`.
pub async fn run_with_timeout(_delay_ms: u64, _timeout_ms: u64) -> anyhow::Result<&'static str> {
    todo!("Day 19: implement run_with_timeout with tokio::time::timeout")
}

/// Maps each string to its length concurrently, bounded by `max_concurrency` permits.
pub async fn bounded_map_async(
    _items: Vec<String>,
    _max_concurrency: usize,
) -> anyhow::Result<Vec<usize>> {
    let _ = Arc::new(Semaphore::new(1));
    todo!("Day 19: implement bounded_map_async with Semaphore")
}

/// Races two timers using `tokio::select!` and returns `"first"` or `"second"`.
pub async fn race_two_tasks(_first_ms: u64, _second_ms: u64) -> &'static str {
    todo!("Day 19: implement race_two_tasks with tokio::select!")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_day_19_ready() {
        assert_eq!(env!("CARGO_PKG_NAME"), "day-19");
    }

    #[tokio::test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 19"]
    async fn test_run_concurrent_tasks() {
        let mut out = run_concurrent_tasks(vec![1, 2, 3, 4]).await;
        out.sort_unstable();
        assert_eq!(out, vec![2, 4, 6, 8]);
    }

    #[tokio::test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 19"]
    async fn test_run_with_timeout() {
        assert_eq!(run_with_timeout(10, 200).await.unwrap(), "completed");
        assert!(run_with_timeout(200, 20).await.is_err());
    }

    #[tokio::test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 19"]
    async fn test_bounded_map_async() {
        let mut lens = bounded_map_async(
            vec![
                String::from("rust"),
                String::from("tokio"),
                String::from("axum"),
            ],
            2,
        )
        .await
        .unwrap();
        lens.sort_unstable();
        assert_eq!(lens, vec![4, 4, 5]);
    }

    #[tokio::test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 19"]
    async fn test_race_two_tasks() {
        assert_eq!(race_two_tasks(10, 120).await, "first");
        assert_eq!(race_two_tasks(120, 10).await, "second");
    }
}
