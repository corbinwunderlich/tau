use crate::{
    hir::{Block, Expr, Type, Typed},
    lexer::pool,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalId(u32);

impl LocalId {
    pub(crate) const fn new(id: u32) -> Self {
        Self(id)
    }

    pub(crate) const fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlobalId(u32);

impl GlobalId {
    pub(crate) const fn new(id: u32) -> Self {
        Self(id)
    }

    pub(crate) const fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionId(u32);

impl FunctionId {
    pub(crate) const fn new(id: u32) -> Self {
        Self(id)
    }

    pub(crate) const fn index(self) -> usize {
        self.0 as usize
    }
}

pub struct Program<'a> {
    pub globals: &'a [Global<'a>],

    pub functions: &'a [Function<'a>],
    pub entry: FunctionId,
}

impl<'a> Program<'a> {
    #[must_use]
    pub const fn global(&self, id: GlobalId) -> Global<'a> {
        self.globals[id.index()]
    }

    #[must_use]
    pub const fn function(&self, id: FunctionId) -> &'a Function<'a> {
        &self.functions[id.index()]
    }
}

pub struct Function<'a> {
    pub name: pool::Index,
    pub signature: FnSig<'a>,
    pub locals: &'a [Local],
    pub body: Block<'a>,
}

#[derive(Clone, Copy)]
pub struct FnSig<'a> {
    pub params: &'a [Type],
    pub ret: Type,
}

#[derive(Clone, Copy)]
pub struct Global<'a> {
    pub name: pool::Index,
    pub init: &'a Typed<Expr<'a>>,
}

#[derive(Clone, Copy)]
pub struct Local {
    pub name: pool::Index,
    pub ty: Type,
}
