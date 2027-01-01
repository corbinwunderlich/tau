pub use crate::hir::FunctionSignature;
use crate::{
    hir::Type,
    mem::{Allocator, Value},
    vm::Heap,
};

#[derive(Clone, Copy)]
pub struct Natives<A: Allocator + 'static> {
    funcs: &'static [NativeFn<A>],
    decls: &'static [NativeDeclaration],
}

impl<A: Allocator + 'static> Natives<A> {
    #[must_use]
    pub const fn new(funcs: &'static [NativeFn<A>], decls: &'static [NativeDeclaration]) -> Self {
        Self { funcs, decls }
    }
}

impl<A: Allocator> From<Natives<A>> for &'static [NativeFn<A>] {
    fn from(natives: Natives<A>) -> Self {
        natives.funcs
    }
}

impl<A: Allocator> From<&Natives<A>> for &'static [NativeFn<A>] {
    fn from(natives: &Natives<A>) -> Self {
        natives.funcs
    }
}

impl<A: Allocator> From<Natives<A>> for &'static [NativeDeclaration] {
    fn from(natives: Natives<A>) -> Self {
        natives.decls
    }
}

impl<A: Allocator> From<&Natives<A>> for &'static [NativeDeclaration] {
    fn from(natives: &Natives<A>) -> Self {
        natives.decls
    }
}

#[macro_export]
macro_rules! natives {
    ($allocator:ty : $($native:ident),+ $(,)?) => {
        Natives::new(&[$($native::<$allocator>().func),+], &[$($native::<$allocator>().decl),+])
    };
}

#[derive(Clone, Copy)]
pub struct NativeDeclaration {
    pub name: &'static str,
    pub signature: FunctionSignature<'static>,
}

pub type NativeFn<A = Heap> = fn(allocator: &mut A, args: &[Value]) -> Value;

#[derive(Clone)]
pub struct Native<A: Allocator> {
    pub decl: NativeDeclaration,
    pub func: NativeFn<A>,
}

pub trait Param<'a> {
    const TYPE: Type;

    fn get(value: Value, allocator: &'a impl Allocator) -> Self;
}

pub trait Return {
    const TYPE: Type;

    fn into_value(self) -> Value;
}

impl<'a> Param<'a> for i64 {
    const TYPE: Type = Type::Int;

    fn get(value: Value, _: &'a impl Allocator) -> Self {
        unsafe { value.int }
    }
}

impl<'a> Param<'a> for bool {
    const TYPE: Type = Type::Bool;

    fn get(value: Value, _: &'a impl Allocator) -> Self {
        unsafe { value.bool }
    }
}

impl<'a> Param<'a> for &'a str {
    const TYPE: Type = Type::Str;

    fn get(value: Value, allocator: &'a impl Allocator) -> Self {
        allocator.get_str(unsafe { value.byte } as usize)
    }
}

impl Return for () {
    const TYPE: Type = Type::Unit;

    fn into_value(self) -> Value {
        Value::default()
    }
}

impl Return for i64 {
    const TYPE: Type = Type::Int;

    fn into_value(self) -> Value {
        Value { int: self }
    }
}

impl Return for bool {
    const TYPE: Type = Type::Bool;

    fn into_value(self) -> Value {
        Value { bool: self }
    }
}
