use core::fmt;

use tau_macros::Spanned;

use crate::{
    ast::{Dump, Expr, Stmt},
    source::Spanned,
};

#[derive(Debug, PartialEq, Eq, Spanned)]
pub struct Block<'a> {
    pub stmts: &'a [Spanned<Stmt<'a>>],
    pub ret: Option<&'a Spanned<Return<'a>>>,
}

impl fmt::Display for Dump<'_, Block<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(block")?;

        for stmt in self.node.stmts {
            write!(f, " {}", Dump::new(stmt, self.pool))?;
        }

        if let Some(ret) = self.node.ret {
            write!(f, " {}", Dump::new(ret, self.pool))?;
        }

        f.write_str(")")
    }
}

#[derive(Debug, PartialEq, Eq, Spanned)]
pub struct Return<'a>(pub Option<Spanned<Expr<'a>>>);

impl fmt::Display for Dump<'_, Return<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(return")?;

        if let Some(expr) = &self.node.0 {
            write!(f, " {}", Dump::new(expr, self.pool))?;
        }

        f.write_str(")")
    }
}
