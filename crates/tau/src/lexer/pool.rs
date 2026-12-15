use alloc::vec::Vec;
use core::num::NonZeroU32;

use bumpalo::Bump;
#[cfg(not(feature = "std"))]
use hashbrown::HashMap;
use rustc_hash::FxBuildHasher;
#[cfg(feature = "std")]
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Index(NonZeroU32);

impl Index {
    const fn new(index: u32) -> Self {
        Self(NonZeroU32::new(index).expect("more than four billion strings were interned"))
    }

    const fn get(self) -> u32 {
        self.0.get()
    }
}

mod private {
    pub trait Sealed {}
}

pub trait PoolState: private::Sealed {}

pub struct Lexing<'a> {
    map: HashMap<&'a str, Index, FxBuildHasher>,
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

impl<'a> Pool<Lexing<'a>> {
    #[must_use]
    pub fn new(arena: &'a Bump) -> Self {
        Self(Lexing {
            map: HashMap::default(),
            vec: Vec::new(),

            arena,
        })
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
}
