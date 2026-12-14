use std::sync::{Arc, Mutex, mpsc};
use std::thread;

/// Thread-safe counter backed by `Arc<Mutex<usize>>`.
#[derive(Debug, Clone, Default)]
pub struct ConcurrentCounter {
    inner: Arc<Mutex<usize>>,
}

impl ConcurrentCounter {
    pub fn new(_initial: usize) -> Self {
        let _ = &self_unused_hint;
        todo!("Day 18: implement ConcurrentCounter::new")
    }

    pub fn increment(&self, _by: usize) {
        let _ = &self.inner;
        todo!("Day 18: implement ConcurrentCounter::increment")
    }

    pub fn value(&self) -> usize {
        todo!("Day 18: implement ConcurrentCounter::value")
    }
}

fn self_unused_hint() {}

/// Counts total whitespace-separated words across `chunks` using scoped OS threads.
pub fn parallel_word_count(_chunks: &[&str]) -> usize {
    let _ = thread::available_parallelism();
    todo!("Day 18: implement parallel_word_count using thread::scope")
}

/// Processes strings across spawned worker threads and collects lengths via `mpsc::channel`.
pub fn process_batches_with_channels(_inputs: Vec<String>) -> Vec<usize> {
    let (_tx, _rx) = mpsc::channel::<usize>();
    todo!("Day 18: implement process_batches_with_channels")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_day_18_ready() {
        assert_eq!(env!("CARGO_PKG_NAME"), "day-18");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 18"]
    fn test_concurrent_counter() {
        let counter = ConcurrentCounter::new(0);
        let mut handles = Vec::new();
        for _ in 0..8 {
            let c = counter.clone();
            handles.push(thread::spawn(move || {
                for _ in 0..100 {
                    c.increment(1);
                }
            }));
        }
        for h in handles {
            h.join().unwrap();
        }
        assert_eq!(counter.value(), 800);
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 18"]
    fn test_parallel_word_count() {
        let chunks = ["rust is fast", "safe concurrency", "no data races here"];
        assert_eq!(parallel_word_count(&chunks), 9);
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 18"]
    fn test_process_batches_with_channels() {
        let mut out = process_batches_with_channels(vec![
            String::from("a"),
            String::from("rust"),
            String::from("tokio"),
        ]);
        out.sort_unstable();
        assert_eq!(out, vec![1, 4, 5]);
    }
}
