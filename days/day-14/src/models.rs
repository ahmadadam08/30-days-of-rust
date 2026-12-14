/// Recursive arithmetic AST node demonstrating heap indirection via `Box<T>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExprNode {
    Value(i64),
    Add(Box<ExprNode>, Box<ExprNode>),
    Mul(Box<ExprNode>, Box<ExprNode>),
}

impl ExprNode {
    /// Evaluates the expression tree recursively.
    pub fn eval(&self) -> i64 {
        todo!("Day 14: implement ExprNode::eval")
    }
}

/// Domain note stored in `InMemoryStore`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteItem {
    pub id: u64,
    pub title: String,
    pub tags: Vec<String>,
}
