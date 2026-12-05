use core::num::NonZeroU32;

use alloc::vec::Vec;

mod entry;
pub use entry::Entry;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Pos {
    pub offset: u32,
}

impl Pos {
    #[must_use]
    pub const fn new(offset: u32) -> Self {
        Self { offset }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: Pos,
    pub end: Pos,
}

impl Span {
    #[must_use]
    pub const fn new(start: Pos, end: Pos) -> Self {
        Self { start, end }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Location {
    pub line: NonZeroU32,
    pub col: NonZeroU32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Id(u32);

#[derive(Default, Clone)]
pub struct Map<'src> {
    entries: Vec<Entry<'src>>,
}

impl<'src> Map<'src> {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, entry: Entry<'src>) -> Id {
        self.entries.push(entry);

        Id(self.entries.len() as u32 - 1)
    }

    #[must_use]
    pub fn get(&self, id: Id) -> &Entry<'src> {
        &self.entries[id.0 as usize]
    }
}
