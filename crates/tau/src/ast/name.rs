use core::fmt;

use tau_macros::Spanned;

use crate::{ast::Dump, lexer::pool};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Spanned)]
pub struct Ident(pool::Index);

impl Ident {
    #[must_use]
    pub const fn new(index: pool::Index) -> Self {
        Self(index)
    }

    #[must_use]
    pub(crate) const fn index(self) -> pool::Index {
        self.0
    }
}

impl fmt::Display for Dump<'_, Ident> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.pool.resolve(self.node.0))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Spanned)]
pub struct Type(pool::Index);

impl Type {
    #[must_use]
    pub const fn new(index: pool::Index) -> Self {
        Self(index)
    }

    #[must_use]
    pub(crate) const fn index(self) -> pool::Index {
        self.0
    }
}

impl fmt::Display for Dump<'_, Type> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.pool.resolve(self.node.0))
    }
}
