use core::ops::{Deref, Range};

use alloc::{borrow::Cow, vec::Vec};

use crate::hir;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Pos {
    pub offset: u32,
}

impl Pos {
    #[must_use]
    pub const fn new(offset: u32) -> Self {
        Self { offset }
    }

    #[must_use]
    pub const fn span_to(self, end: Self) -> Span {
        Span { start: self, end }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: Pos,
    pub end: Pos,
}

impl From<Span> for Range<usize> {
    fn from(span: Span) -> Self {
        Self {
            start: span.start.offset as usize,
            end: span.end.offset as usize,
        }
    }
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

    #[must_use]
    pub const fn to(self, end: Self) -> Self {
        Self::between(self, end)
    }
}

pub trait HasSpan {
    fn span(&self) -> Span;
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

    pub fn typed(self, ty: hir::Type) -> hir::Typed<T> {
        hir::Typed(self.0, ty, self.1)
    }
}

impl<T> HasSpan for Spanned<T> {
    fn span(&self) -> Span {
        self.1
    }
}

#[derive(Clone)]
pub struct Entry<'src> {
    pub name: Cow<'src, str>,
    pub text: Cow<'src, str>,

    pub(crate) start_offset: u32,
}

impl<'src> Entry<'src> {
    fn new(
        name: impl Into<Cow<'src, str>>,
        text: impl Into<Cow<'src, str>>,
        start_offset: u32,
    ) -> Self {
        let text = text.into();

        Self {
            name: name.into(),
            text,

            start_offset,
        }
    }

    #[cfg(test)]
    pub fn new_test(text: impl Into<Cow<'src, str>>) -> Self {
        Self::new("", text, 0)
    }

    #[must_use]
    pub const fn normalize(&self, pos: Pos) -> Pos {
        Pos::new(pos.offset - self.start_offset)
    }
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

    pub fn add(&mut self, name: impl Into<Cow<'src, str>>, text: impl Into<Cow<'src, str>>) -> Id {
        let start_offset = self
            .entries
            .last()
            .map_or(0, |entry| entry.start_offset + entry.text.len() as u32 + 1);

        self.entries.push(Entry::new(name, text, start_offset));

        Id(self.entries.len() as u32 - 1)
    }

    #[must_use]
    pub fn get(&self, id: Id) -> &Entry<'src> {
        &self.entries[id.0 as usize]
    }

    #[must_use]
    pub fn entry_for(&self, pos: Pos) -> &Entry<'src> {
        let index = self
            .entries
            .partition_point(|entry| entry.start_offset <= pos.offset)
            - 1;

        &self.entries[index]
    }

    #[must_use]
    pub fn localize(&self, span: Span) -> Span {
        let entry = self.entry_for(span.start);

        Span {
            start: Pos::new(span.start.offset - entry.start_offset),
            end: Pos::new(span.end.offset - entry.start_offset),
        }
    }
}
