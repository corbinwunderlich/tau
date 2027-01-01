use alloc::vec::Vec;
use core::num::NonZeroU32;

use bumpalo::Bump;

use crate::{HashMap, diagnostics::DiagnosticFmt, native::NativeDeclaration};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Index(NonZeroU32);

impl Index {
    const fn new(index: u32) -> Self {
        Self(NonZeroU32::new(index).expect("more than four billion strings were interned"))
    }

    const fn get(self) -> u32 {
        self.0.get()
    }

    pub(crate) const fn index(self) -> usize {
        self.get() as usize - 1
    }
}

impl DiagnosticFmt for Index {
    fn fmt(
        &self,
        pool: &Pool<self::Resolved>,
        f: &mut core::fmt::Formatter<'_>,
    ) -> core::fmt::Result {
        f.write_str(pool.resolve(*self))
    }
}

mod private {
    pub trait Sealed {}
}

pub trait PoolState: private::Sealed {}

pub struct Lexing<'a> {
    map: HashMap<&'a str, Index>,
    vec: Vec<&'a str>,

    arena: &'a Bump,
}

impl private::Sealed for Lexing<'_> {}
impl PoolState for Lexing<'_> {}

#[derive(Debug, PartialEq, Eq)]
pub struct Resolved<'a> {
    vec: &'a [&'a str],
}

impl private::Sealed for Resolved<'_> {}
impl PoolState for Resolved<'_> {}

#[derive(Debug, PartialEq, Eq)]
pub struct Pool<State: PoolState>(State);

pub mod builtin {
    use super::Index;

    pub const INT: Index = Index::new(1);
    pub const BOOL: Index = Index::new(2);
    pub const STR: Index = Index::new(3);

    pub const ENTRYPOINT_FUNC: Index = Index::new(4);

    pub const NAMES: &[&str] = &["Int", "Bool", "Str", "$entrypoint"];
}

impl<'a> Pool<Lexing<'a>> {
    #[must_use]
    pub fn new(arena: &'a Bump) -> Self {
        Self::seeded(arena, [])
    }

    #[must_use]
    pub fn with_natives(arena: &'a Bump, natives: impl Into<&'static [NativeDeclaration]>) -> Self {
        Self::seeded(arena, natives.into().iter().map(|native| native.name))
    }

    #[must_use]
    pub fn seeded(arena: &'a Bump, seeds: impl IntoIterator<Item = &'static str>) -> Self {
        let mut pool = Self(Lexing {
            map: HashMap::default(),
            vec: Vec::new(),

            arena,
        });

        for name in builtin::NAMES {
            pool.insert(name);
        }

        for seed in seeds {
            pool.insert(seed);
        }

        pool
    }

    pub fn insert(&mut self, identifier: &str) -> Index {
        if let Some(index) = self.0.map.get(identifier) {
            return *index;
        }

        let index = Index::new(self.0.vec.len().saturating_add(1) as u32);

        let identifier = &*self.0.arena.alloc_str(identifier);

        self.0.vec.push(identifier);
        self.0.map.insert(identifier, index);

        index
    }

    #[must_use]
    pub fn resolve(self) -> Pool<Resolved<'a>> {
        Pool(Resolved {
            vec: self.0.arena.alloc_slice_copy(&self.0.vec),
        })
    }
}

impl<'a> Pool<Resolved<'a>> {
    #[must_use]
    pub const fn resolve(&self, index: Index) -> &'a str {
        self.0.vec[index.get() as usize - 1]
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        self.0.vec.len()
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.0.vec.is_empty()
    }

    #[must_use]
    pub fn index_of(&self, identifier: &str) -> Option<Index> {
        self.0
            .vec
            .iter()
            .position(|&interned| interned == identifier)
            .map(|index| Index::new(index as u32 + 1))
    }
}
