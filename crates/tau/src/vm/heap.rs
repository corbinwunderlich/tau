use alloc::vec::Vec;

use crate::mem::Allocator;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tag {
    Str,
}

impl From<u8> for Tag {
    fn from(value: u8) -> Self {
        match value {
            0 => Self::Str,
            _ => unreachable!("{value} must be convertible to Tag"),
        }
    }
}

#[derive(Default)]
pub struct Heap {
    arena: Vec<u8>,
}

struct Header<'a> {
    tag: Tag,
    data: &'a [u8],
}

impl Heap {
    #[must_use]
    pub const fn new() -> Self {
        Self { arena: Vec::new() }
    }

    fn push(&mut self, tag: Tag, data: &[u8]) -> usize {
        self.arena.resize(self.arena.len().next_multiple_of(8), 0);

        let offset = self.arena.len();

        self.arena.extend_from_slice(&(tag as u8).to_ne_bytes());
        self.arena.extend_from_slice(&data.len().to_ne_bytes());
        self.arena.extend_from_slice(data);

        offset
    }

    #[must_use]
    fn header(&self, offset: usize) -> Header<'_> {
        let tag = self.arena[offset].into();

        let len = usize::from_ne_bytes(
            self.arena[offset + size_of::<Tag>()..][..size_of::<usize>()]
                .try_into()
                .expect("len must be usize bytes"),
        );

        Header {
            tag,
            data: &self.arena[offset + size_of::<Tag>() + size_of::<usize>()..][..len],
        }
    }
}

impl Allocator for Heap {
    fn alloc_str(&mut self, string: &str) -> usize {
        self.push(Tag::Str, string.as_bytes())
    }

    fn get_str(&self, offset: usize) -> &str {
        let header = self.header(offset);

        debug_assert_eq!(header.tag, Tag::Str);

        str::from_utf8(header.data).expect("data must be valid utf8")
    }
}
