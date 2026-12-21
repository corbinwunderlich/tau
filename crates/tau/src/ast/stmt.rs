use core::fmt;

use tau_macros::Spanned;

use crate::{
    ast::{Dump, Expr, Ident, Type},
    source::{HasSpan, Spanned},
};

#[derive(Debug, PartialEq, Eq, Spanned)]
pub enum Stmt<'a> {
    Empty,
    VarDecl(VarDecl<'a>),
    Assignment(Assignment<'a>),
    Expr(Spanned<Expr<'a>>),
}

const _: () = assert!(size_of::<Stmt>() <= 40);

impl fmt::Display for Dump<'_, Stmt<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.node {
            Stmt::Empty => f.write_str("(empty)"),
            Stmt::VarDecl(decl) => Dump::new(decl, self.pool).fmt(f),
            Stmt::Assignment(assignment) => Dump::new(assignment, self.pool).fmt(f),
            Stmt::Expr(expr) => Dump::new(expr, self.pool).fmt(f),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Spanned)]
pub struct VarDecl<'a> {
    pub ident: Spanned<Ident>,
    pub ty: Spanned<Type>,
    pub definition: Option<&'a Spanned<Expr<'a>>>,
}

impl HasSpan for VarDecl<'_> {
    fn span(&self) -> crate::source::Span {
        self.ident.span().to(self
            .definition
            .map_or_else(|| self.ty.span(), Spanned::span))
    }
}

impl fmt::Display for Dump<'_, VarDecl<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "(var {} {}",
            Dump::new(&self.node.ident, self.pool),
            Dump::new(&self.node.ty, self.pool)
        )?;

        if let Some(definition) = self.node.definition {
            write!(f, " = {}", Dump::new(definition, self.pool))?;
        }

        f.write_str(")")
    }
}

#[derive(Debug, PartialEq, Eq, Spanned)]
pub struct Assignment<'a> {
    pub target: &'a Spanned<Expr<'a>>,
    pub value: &'a Spanned<Expr<'a>>,
}

impl fmt::Display for Dump<'_, Assignment<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "(assign {} = {})",
            Dump::new(self.node.target, self.pool),
            Dump::new(self.node.value, self.pool)
        )
    }
}
