use core::fmt;

use crate::{
    ast::Dump,
    hir::{Block, Ty, Type},
    lexer::pool,
    vm::NativeFn,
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

impl fmt::Display for Dump<'_, LocalId> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "(local {})", self.node.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlobalId(u32);

impl fmt::Display for GlobalId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "(global {})", self.0)
    }
}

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

impl Ty for FunctionId {
    fn ty(&self) -> Type {
        Type::Fn(*self)
    }
}

impl fmt::Display for FunctionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "(function {})", self.0)
    }
}

pub struct Program<'a> {
    pub globals: &'a [Global],

    pub functions: &'a [Function<'a>],
    pub entry: FunctionId,
}

impl<'a> Program<'a> {
    #[must_use]
    pub const fn global(&self, id: GlobalId) -> Global {
        self.globals[id.index()]
    }

    #[must_use]
    pub const fn function(&self, id: FunctionId) -> &'a Function<'a> {
        &self.functions[id.index()]
    }
}

impl fmt::Display for Dump<'_, Program<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(program")?;

        for global in self.node.globals {
            write!(f, " {}", Dump::new(global, self.pool))?;
        }

        for function in self.node.functions {
            write!(f, " {}", Dump::new(function, self.pool))?;
        }

        write!(f, " entry {})", Dump::new(&self.node.entry, self.pool))
    }
}

pub enum Function<'a> {
    Native {
        name: &'static str,
        signature: FunctionSignature<'a>,
        func: NativeFn,
    },
    Bytecode {
        name: pool::Index,
        signature: FunctionSignature<'a>,
        locals: &'a [Local],
        body: Block<'a>,
    },
}

impl fmt::Display for Dump<'_, Function<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Function::Bytecode {
            name,
            signature,
            locals,
            body,
        } = self.node
        else {
            return Ok(());
        };

        write!(
            f,
            "(function {} {}",
            self.pool.resolve(*name),
            Dump::new(signature, self.pool)
        )?;

        for local in *locals {
            write!(f, " {}", Dump::new(local, self.pool))?;
        }

        write!(f, " {})", Dump::new(body, self.pool))
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FunctionSignature<'a> {
    pub params: &'a [Type],
    pub ret: Type,
}

impl fmt::Display for Dump<'_, FunctionSignature<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "(sig (")?;

        for param in self.node.params {
            write!(f, "{param},")?;
        }

        write!(f, ") -> {})", self.node.ret)
    }
}

#[derive(Clone, Copy)]
pub struct Global {
    pub name: pool::Index,
    pub ty: Type,
}

impl Ty for Global {
    fn ty(&self) -> Type {
        self.ty
    }
}

impl fmt::Display for Dump<'_, Global> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "(global:{} {})",
            self.node.ty(),
            self.pool.resolve(self.node.name),
        )
    }
}

#[derive(Clone, Copy)]
pub struct Local {
    pub name: pool::Index,
    pub ty: Type,
}

impl Ty for Local {
    fn ty(&self) -> Type {
        self.ty
    }
}

impl fmt::Display for Dump<'_, Local> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "(local:{} {})",
            self.node.ty(),
            self.pool.resolve(self.node.name),
        )
    }
}
