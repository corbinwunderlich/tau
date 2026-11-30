use core::num::NonZeroU32;

use alloc::boxed::Box;

use crate::source::{Location, Pos};

#[derive(Clone)]
pub struct Entry {
    line_offsets: Box<[u32]>,

    pub name: Box<str>,
    pub text: Box<str>,
}

impl Entry {
    pub fn new(name: impl Into<Box<str>>, text: impl Into<Box<str>>) -> Self {
        let text = text.into();

        Entry {
            line_offsets: text
                .lines()
                .map(|line| line.as_ptr() as u32 - (text.as_ptr() as u32))
                .collect(),

            name: name.into(),
            text,
        }
    }

    fn find_line_start_idx(&self, offset: u32) -> u32 {
        self.line_offsets.partition_point(|start| *start <= offset) as u32 - 1
    }

    #[must_use]
    pub fn resolve(&self, pos: Pos) -> Location {
        let line = self.find_line_start_idx(pos.offset);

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
}

#[cfg(test)]
mod tests {
    use super::*;
    use assert2::check;
    use indoc::indoc;

    #[test]
    fn test_new() {
        let entry = Entry::new(
            "",
            indoc! {"
                line
                line
                line
            "},
        );

        check!(*entry.line_offsets == [0, 5, 10]);
    }

    #[test]
    fn test_resolve() {
        let entry = Entry::new(
            "",
            indoc! {"
                line1
                line2
                line3
            "},
        );

        check!(
            entry.resolve(Pos::new(6))
                == Location {
                    line: NonZeroU32::new(2).unwrap(),
                    col: NonZeroU32::new(1).unwrap()
                }
        );
    }
}
