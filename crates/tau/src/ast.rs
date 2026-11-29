use core::fmt;

use bumpalo::boxed::Box;

use crate::lexer::pool::{self, Pool};

pub mod node;

#[derive(Debug, PartialEq, Eq)]
pub struct Ast<'a> {
    pub nodes: Box<'a, [node::Stmt<'a>]>,
}

impl fmt::Display for Dump<'_, Ast<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(ast")?;

        for node in self.node.nodes.iter() {
            write!(f, " {}", Dump::new(node, self.pool))?;
        }

        f.write_str(")")
    }
}

pub struct Dump<'a, T> {
    node: &'a T,
    pool: &'a Pool<pool::Resolved>,
}

impl<'a, T> Dump<'a, T> {
    pub fn new(node: &'a T, pool: &'a Pool<pool::Resolved>) -> Self {
        Self { node, pool }
    }
}
