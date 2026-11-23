use core::num::NonZeroUsize;

use alloc::boxed::Box;

use crate::source::{Location, Pos};

#[derive(Clone)]
pub struct Entry {
    line_offsets: Box<[usize]>,

    pub name: Box<str>,
    pub text: Box<str>,
}

impl Entry {
    pub fn new(name: impl Into<Box<str>>, text: impl Into<Box<str>>) -> Self {
        let text = text.into();

        Entry {
            line_offsets: text
                .lines()
                .map(|line| line.as_ptr() as usize - (text.as_ptr() as usize))
                .collect(),

            name: name.into(),
            text,
        }
    }

    fn find_line_start_idx(&self, offset: usize) -> usize {
        self.line_offsets.partition_point(|start| *start <= offset) - 1
    }

    pub fn resolve(&self, pos: Pos) -> Location {
        let line = self.find_line_start_idx(pos.offset);

        Location {
            line: NonZeroUsize::new(line + 1).unwrap(),
            col: NonZeroUsize::new(pos.offset - self.line_offsets[line] + 1).unwrap(),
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
                    line: NonZeroUsize::new(2).unwrap(),
                    col: NonZeroUsize::new(1).unwrap()
                }
        );
    }
}
