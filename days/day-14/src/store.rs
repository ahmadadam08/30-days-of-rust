use std::cell::RefCell;
use std::rc::Rc;

use crate::models::NoteItem;

/// Single-threaded shared append-only log backed by `Rc<RefCell<Vec<String>>>`.
#[derive(Debug, Clone, Default)]
pub struct SharedLog {
    inner: Rc<RefCell<Vec<String>>>,
}

impl SharedLog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&self, _msg: &str) {
        let _ = &self.inner;
        todo!("Day 14: implement SharedLog::push using borrow_mut")
    }

    pub fn entries(&self) -> Vec<String> {
        todo!("Day 14: implement SharedLog::entries using borrow")
    }
}

/// Modular in-memory store for `NoteItem` records.
#[derive(Debug, Default)]
pub struct InMemoryStore {
    next_id: u64,
    items: Vec<NoteItem>,
}

impl InMemoryStore {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            items: Vec::new(),
        }
    }

    pub fn insert(&mut self, _title: impl Into<String>, _tags: Vec<String>) -> NoteItem {
        let _ = (self.next_id, &self.items);
        todo!("Day 14: implement InMemoryStore::insert")
    }

    pub fn find_by_tag(&self, _tag: &str) -> Vec<&NoteItem> {
        todo!("Day 14: implement InMemoryStore::find_by_tag")
    }

    pub fn all(&self) -> &[NoteItem] {
        &self.items
    }
}
