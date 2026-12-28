use core::fmt;

use tau_macros::Spanned;

use crate::{
    ast::Dump,
    hir::{Expr, Stmt, Ty, Type, Typed},
    source::Spanned,
};

pub struct Block<'a> {
    pub stmts: &'a [Spanned<Stmt<'a>>],
    pub ret: Option<Return<'a>>,
}

impl Ty for Block<'_> {
    fn ty(&self) -> Type {
        if self.ret.is_some() {
            return Type::Never;
        }

        self.stmts.last().map_or(Type::Unit, |stmt| stmt.ty())
    }
}

impl fmt::Display for Dump<'_, Block<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(block")?;

        for stmt in self.node.stmts {
            write!(f, " {}", Dump::new(stmt, self.pool))?;
        }

        if let Some(ret) = &self.node.ret {
            write!(f, " {}", Dump::new(ret, self.pool))?;
        }

        f.write_str(")")
    }
}

#[derive(Spanned)]
pub struct Return<'a> {
    pub value: Option<&'a Typed<Expr<'a>>>,
}

impl Ty for Return<'_> {
    fn ty(&self) -> Type {
        self.value.map_or(Type::Unit, Typed::ty)
    }
}

impl fmt::Display for Dump<'_, Return<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(return")?;

        if let Some(value) = self.node.value {
            write!(f, " {}", Dump::new(value, self.pool))?;
        }

        f.write_str(")")
    }
}
