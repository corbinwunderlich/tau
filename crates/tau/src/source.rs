use core::{num::NonZeroU32, ops::Deref};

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

    #[must_use]
    pub const fn between(start: Self, end: Self) -> Self {
        Self::new(start.start, end.end)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spanned<T>(pub T, pub Span);

impl<T> Deref for Spanned<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> AsRef<T> for Spanned<T> {
    fn as_ref(&self) -> &T {
        &self.0
    }
}

impl<T> Spanned<T> {
    pub fn into_inner(self) -> T {
        self.0
    }

    pub const fn span(&self) -> Span {
        self.1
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
