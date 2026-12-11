use core::fmt;

use crate::{
    lexer::pool::{self, Pool},
    source::Spanned,
};

pub mod node;

#[derive(Debug, PartialEq, Eq)]
pub struct Ast<'a> {
    pub nodes: &'a [&'a Spanned<node::Stmt<'a>>],
}

impl fmt::Display for Dump<'_, Ast<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(ast")?;

        for node in self.node.nodes {
            write!(f, " {}", Dump::new(*node, self.pool))?;
        }

        f.write_str(")")
    }
}

pub struct Dump<'a, T> {
    node: &'a T,
    pool: &'a Pool<pool::Resolved<'a>>,
}

impl<'a, T> Dump<'a, T> {
    pub const fn new(node: &'a T, pool: &'a Pool<pool::Resolved>) -> Self {
        Self { node, pool }
    }
}
