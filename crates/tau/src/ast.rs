use core::fmt;

use crate::{
    lexer::pool::{self, Pool},
    source::Spanned,
};

mod item;
pub use item::*;

mod stmt;
pub use stmt::*;

mod block;
pub use block::*;

mod expr;
pub use expr::*;

pub mod op;

mod name;
pub use name::*;

#[derive(Debug, PartialEq, Eq)]
pub struct Ast<'a> {
    pub nodes: &'a [Spanned<Item<'a>>],
    pub pool: Pool<pool::Resolved<'a>>,
}

impl fmt::Display for Dump<'_, Ast<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(ast")?;

        for node in self.node.nodes {
            write!(f, " {}", Dump::new(node, self.pool))?;
        }

        f.write_str(")")
    }
}

pub struct Dump<'a, T> {
    pub(crate) node: &'a T,
    pub(crate) pool: &'a Pool<pool::Resolved<'a>>,
}

impl<'a, T> Dump<'a, T> {
    pub const fn new(node: &'a T, pool: &'a Pool<pool::Resolved>) -> Self {
        Self { node, pool }
    }
}

impl<T: fmt::Display> fmt::Display for Dump<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.node)
    }
}

impl<'a, T> fmt::Display for Dump<'a, Spanned<T>>
where
    Dump<'a, T>: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Dump::new(self.node.as_ref(), self.pool).fmt(f)
    }
}
