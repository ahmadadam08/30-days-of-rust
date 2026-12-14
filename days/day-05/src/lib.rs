/// Domain model representing a blog or scraped article.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Article {
    pub title: String,
    pub author: String,
    pub tags: Vec<String>,
    pub published: bool,
}

impl Article {
    /// Creates a new unpublished `Article` with an empty tag list.
    pub fn new(_title: impl Into<String>, _author: impl Into<String>) -> Self {
        todo!("Day 05: implement Article::new")
    }

    /// Formats a human-readable summary line: `"<title> by <author> [published|draft]"`.
    pub fn summary(&self) -> String {
        todo!("Day 05: implement Article::summary")
    }

    /// Adds a lowercase, trimmed tag if it is non-empty and not already present.
    pub fn add_tag(&mut self, _tag: &str) {
        todo!("Day 05: implement Article::add_tag")
    }

    /// Marks the article as published.
    pub fn publish(&mut self) {
        todo!("Day 05: implement Article::publish")
    }

    /// Returns whether the article is currently published.
    pub fn is_published(&self) -> bool {
        todo!("Day 05: implement Article::is_published")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_day_05_ready() {
        assert_eq!(env!("CARGO_PKG_NAME"), "day-05");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 05"]
    fn test_article_lifecycle() {
        let mut article = Article::new("Belajar Rust", "Ahmad");
        assert!(!article.is_published());
        assert_eq!(article.summary(), "Belajar Rust by Ahmad [draft]");

        article.publish();
        assert!(article.is_published());
        assert_eq!(article.summary(), "Belajar Rust by Ahmad [published]");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 05"]
    fn test_article_tags_dedup_and_normalize() {
        let mut article = Article::new("Async Rust", "Ahmad");
        article.add_tag("  Rust ");
        article.add_tag("rust");
        article.add_tag("Tokio");
        article.add_tag("   ");

        assert_eq!(article.tags, vec!["rust", "tokio"]);
    }
}
