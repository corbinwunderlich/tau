use alloc::{boxed::Box, vec, vec::Vec};
use core::mem;

use bumpalo::{Bump, collections::Vec as BumpVec};

use crate::{
    hir::{self, FunctionId, GlobalId, LocalId, Native, NativeId, Ty},
    lexer::pool::{self, Pool},
};

#[derive(Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct ScopeId(u32);

impl ScopeId {
    fn new() -> Self {
        Self::default()
    }

    #[must_use]
    const fn prev(self) -> Self {
        Self(self.0 - 1)
    }

    #[must_use]
    const fn next(self) -> Self {
        Self(self.0 + 1)
    }
}

pub struct Scope {
    id: ScopeId,

    bindings: Box<[Option<ScopedBinding>]>,
    shadowed: Vec<(pool::Index, Option<ScopedBinding>)>,
}

impl Scope {
    #[must_use]
    fn new(bindings: usize) -> Self {
        Self {
            id: ScopeId::new(),

            bindings: vec![None; bindings].into_boxed_slice(),
            shadowed: Vec::new(),
        }
    }

    pub const fn enter(&mut self) {
        self.id = self.id.next();
    }

    pub fn exit(&mut self) {
        while let Some(&(name, shadowed)) = self.shadowed.last()
            && self.bindings[name.index()].is_some_and(|binding| binding.scope_id == self.id)
        {
            self.bindings[name.index()] = shadowed;
            self.shadowed.pop();
        }

        self.id = self.id.prev();
    }
}

#[derive(Clone, Copy)]
pub enum Binding {
    Local(LocalId),
    Global(GlobalId),
    Function(FunctionId),
    Native(NativeId),
}

#[derive(Clone, Copy)]
struct ScopedBinding {
    binding: Binding,
    scope_id: ScopeId,
}

#[derive(Debug)]
pub enum Error {
    Duplicate,
}

pub struct Table<'arena> {
    functions: Vec<hir::FunctionSignature<'arena>>,
    natives: Box<[hir::Native<'arena>]>,
    globals: BumpVec<'arena, hir::Global>,
    initialized_globals: usize,
    locals: BumpVec<'arena, hir::Local>,

    pub scope: Scope,
}

impl<'arena> Table<'arena> {
    pub fn new(
        arena: &'arena Bump,
        pool: &Pool<pool::Resolved>,
        natives: impl Into<Box<[hir::Native<'arena>]>>,
    ) -> Self {
        let mut table = Self {
            functions: Vec::new(),
            natives: Box::new([]),
            globals: BumpVec::new_in(arena),
            initialized_globals: 0,
            locals: BumpVec::new_in(arena),

            scope: Scope::new(pool.len()),
        };

        let natives = natives.into();

        for (id, Native { name, .. }) in natives.iter().enumerate() {
            let id = NativeId::new(id as u16);

            let Some(name) = pool.index_of(name) else {
                continue;
            };

            table
                .bind(name, Binding::Native(id))
                .expect("natives cannot have naming conflicts");
        }

        table.natives = natives;

        table
    }

    pub fn declare_function(
        &mut self,
        name: pool::Index,
        signature: hir::FunctionSignature<'arena>,
    ) -> Result<(), Error> {
        let id = FunctionId::new(self.functions.len() as u32);

        self.functions.push(signature);
        self.bind(name, Binding::Function(id))
    }

    pub fn declare_global(&mut self, name: pool::Index, ty: hir::Type) -> Result<(), Error> {
        let id = GlobalId::new(self.globals.len() as u32);

        self.globals.push(hir::Global { name, ty });
        self.bind(name, Binding::Global(id))
    }

    pub const fn initialize_next_global(&mut self) -> GlobalId {
        let id = GlobalId::new(self.initialized_globals as u32);

        self.initialized_globals += 1;

        id
    }

    #[must_use]
    const fn is_initialized(&self, id: GlobalId) -> bool {
        id.index() < self.initialized_globals
    }

    pub fn declare_local(&mut self, name: pool::Index, ty: hir::Type) -> Result<LocalId, Error> {
        let id = LocalId::new(self.locals.len() as u32);

        self.locals.push(hir::Local { name, ty });
        self.bind(name, Binding::Local(id)).map(|()| id)
    }

    fn bind(&mut self, name: pool::Index, binding: Binding) -> Result<(), Error> {
        let binding = ScopedBinding {
            binding,
            scope_id: self.scope.id,
        };

        let shadowed = self.scope.bindings[name.index()].replace(binding);
        self.scope.shadowed.push((name, shadowed));

        if shadowed.is_some_and(|shadowed| shadowed.scope_id == self.scope.id) {
            return Err(Error::Duplicate);
        }

        Ok(())
    }

    #[must_use]
    pub fn lookup(&self, name: pool::Index) -> Option<(Binding, hir::Type)> {
        let binding = self.scope.bindings[name.index()]?.binding;

        let ty = match binding {
            Binding::Native(id) => hir::Type::NativeFn(id),
            Binding::Function(id) => hir::Type::Fn(id),
            Binding::Global(id) if self.is_initialized(id) => self.globals[id.index()].ty(),
            Binding::Global(_) => return None,
            Binding::Local(id) => self.locals[id.index()].ty(),
        };

        Some((binding, ty))
    }

    #[must_use]
    pub fn function_signature(&self, id: FunctionId) -> hir::FunctionSignature<'arena> {
        self.functions[id.index()]
    }

    #[must_use]
    pub const fn function_count(&self) -> usize {
        self.functions.len()
    }

    pub fn native_signature(&self, id: NativeId) -> hir::FunctionSignature<'arena> {
        self.natives[id.index()].signature
    }

    #[must_use]
    pub fn global_type(&self, id: GlobalId) -> hir::Type {
        self.globals[id.index()].ty()
    }

    #[must_use]
    pub fn finish_body(&mut self, arena: &'arena Bump) -> &'arena [hir::Local] {
        mem::replace(&mut self.locals, BumpVec::new_in(arena)).into_bump_slice()
    }

    #[must_use]
    pub fn finish_program(
        self,
        arena: &'arena Bump,
    ) -> (&'arena [hir::Global], &'arena [hir::Native<'arena>]) {
        (
            self.globals.into_bump_slice(),
            arena.alloc_slice_fill_iter(self.natives),
        )
    }
}
