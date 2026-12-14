pub mod exporter;
pub mod models;
pub mod store;

pub use exporter::format_store_report;
pub use models::{ExprNode, NoteItem};
pub use store::{InMemoryStore, SharedLog};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_day_14_ready() {
        assert_eq!(env!("CARGO_PKG_NAME"), "day-14");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 14"]
    fn test_box_expr_eval() {
        let expr = ExprNode::Add(
            Box::new(ExprNode::Value(10)),
            Box::new(ExprNode::Mul(
                Box::new(ExprNode::Value(3)),
                Box::new(ExprNode::Value(4)),
            )),
        );
        assert_eq!(expr.eval(), 22);
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 14"]
    fn test_rc_refcell_shared_log() {
        let logger_a = SharedLog::new();
        let logger_b = logger_a.clone();
        logger_a.push("start");
        logger_b.push("done");
        assert_eq!(logger_a.entries(), vec!["start", "done"]);
    }
}
