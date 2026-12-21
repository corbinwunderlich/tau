use core::fmt;

use crate::{
    ast::{Block, Dump, Ident, Stmt, Type},
    source::Spanned,
};
use tau_macros::Spanned;

#[derive(Debug, PartialEq, Eq, Spanned)]
pub enum Item<'a> {
    FunctionDecl(FunctionDecl<'a>),
    Stmt(Spanned<Stmt<'a>>),
}

const _: () = assert!(size_of::<Item>() <= 56);

impl fmt::Display for Dump<'_, Item<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.node {
            Item::FunctionDecl(decl) => Dump::new(decl, self.pool).fmt(f),
            Item::Stmt(stmt) => Dump::new(stmt, self.pool).fmt(f),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Spanned)]
pub struct FunctionDecl<'a> {
    pub ident: Spanned<Ident>,
    pub params: &'a [(Spanned<Ident>, Spanned<Type>)],
    pub ret: Option<Spanned<Type>>,
    pub body: &'a Spanned<Block<'a>>,
}

impl fmt::Display for Dump<'_, FunctionDecl<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "(func {}", Dump::new(&self.node.ident, self.pool))?;

        for (ident, ty) in self.node.params {
            write!(
                f,
                " ({} {})",
                Dump::new(ident, self.pool),
                Dump::new(ty, self.pool)
            )?;
        }

        if let Some(ty) = &self.node.ret {
            write!(f, " {}", Dump::new(ty, self.pool))?;
        }

        write!(f, " {})", Dump::new(self.node.body, self.pool))
    }
}
