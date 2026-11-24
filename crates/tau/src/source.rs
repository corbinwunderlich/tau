use core::num::NonZeroUsize;

use alloc::vec::Vec;

mod entry;
pub use entry::Entry;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Pos {
    pub offset: usize,
}

impl Pos {
    pub fn new(offset: usize) -> Self {
        Self { offset }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: Pos,
    pub end: Pos,
}

impl Span {
    pub fn new(start: Pos, end: Pos) -> Self {
        Self { start, end }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Location {
    pub line: NonZeroUsize,
    pub col: NonZeroUsize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Id(usize);

#[derive(Default, Clone)]
pub struct Map {
    entries: Vec<Entry>,
}

impl Map {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, entry: Entry) -> Id {
        self.entries.push(entry);

        Id(self.entries.len() - 1)
    }

    pub fn get(&self, id: Id) -> &Entry {
        &self.entries[id.0]
    }
}
