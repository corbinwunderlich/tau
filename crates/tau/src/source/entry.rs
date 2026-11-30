use core::num::NonZeroU32;

use alloc::{boxed::Box, vec, vec::Vec};

use crate::source::{Location, Pos};

#[derive(Clone)]
pub struct Entry<'src> {
    line_offsets: Box<[u32]>,

    pub name: Box<str>,
    pub text: &'src str,
}

impl<'src> Entry<'src> {
    pub fn new(name: impl Into<Box<str>>, text: impl Into<&'src str>) -> Self {
        let text = text.into();

        let mut line_offsets: Vec<u32> = vec![0];
        line_offsets.extend(text.match_indices('\n').map(|(i, _)| i as u32 + 1));

        Entry {
            line_offsets: line_offsets.into_boxed_slice(),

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

        check!(*entry.line_offsets == [0, 5, 10, 15]);
    }

    #[test]
    fn test_resolve() {
        check!(
            Entry::new(
                "",
                indoc! {"
                    line1
                    line2
                    line3
                "},
            )
            .resolve(Pos::new(6))
                == Location {
                    line: NonZeroU32::new(2).unwrap(),
                    col: NonZeroU32::new(1).unwrap()
                }
        );

        check!(
            Entry::new("", "").resolve(Pos::new(0))
                == Location {
                    line: NonZeroU32::MIN,
                    col: NonZeroU32::MIN
                }
        );
    }
}
