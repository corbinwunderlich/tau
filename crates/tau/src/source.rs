use core::{
    num::NonZeroU32,
    ops::{Deref, Range},
};

use alloc::{boxed::Box, vec, vec::Vec};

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

#[derive(Clone)]
pub struct Entry<'src> {
    pub name: Box<str>,
    pub text: &'src str,

    pub(crate) start_offset: u32,
    line_offsets: Box<[u32]>,
}

impl<'src> Entry<'src> {
    fn compute_line_starts(text: &str) -> Box<[u32]> {
        let mut starts = vec![0];

        starts.extend(text.match_indices('\n').map(|(i, _)| i as u32 + 1));

        starts.into_boxed_slice()
    }

    fn new(name: impl Into<Box<str>>, text: impl Into<&'src str>, start_offset: u32) -> Self {
        let text = text.into();

        Self {
            name: name.into(),
            text,

            start_offset,
            line_offsets: Self::compute_line_starts(text),
        }
    }

    #[cfg(test)]
    pub fn new_test(text: impl Into<&'src str>) -> Self {
        Self::new("", text, 0)
    }

    fn find_line_start_idx(&self, offset: u32) -> u32 {
        self.line_offsets.partition_point(|start| *start <= offset) as u32 - 1
    }

    #[must_use]
    pub fn resolve(&self, pos: Pos) -> Location {
        let line = self.find_line_start_idx(pos.offset - self.start_offset);

        Location {
            line: NonZeroU32::new(line.saturating_add(1)).unwrap_or(NonZeroU32::MIN),
            col: NonZeroU32::new(
                pos.offset
                    .saturating_sub(self.line_offsets[line as usize])
                    .saturating_add(1),
            )
            .unwrap_or(NonZeroU32::MIN),
        }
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

    pub fn add(&mut self, name: impl Into<Box<str>>, text: impl Into<&'src str>) -> Id {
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

#[cfg(test)]
mod tests {
    use super::*;
    use assert2::check;
    use indoc::indoc;

    #[test]
    fn test_entry_resolve() {
        check!(
            Entry::new_test(indoc! {"
                line1
                line2
                line3
            "},)
            .resolve(Pos::new(6))
                == Location {
                    line: NonZeroU32::new(2).unwrap(),
                    col: NonZeroU32::new(1).unwrap()
                }
        );

        check!(
            Entry::new_test("").resolve(Pos::new(0))
                == Location {
                    line: NonZeroU32::MIN,
                    col: NonZeroU32::MIN
                }
        );
    }
}
