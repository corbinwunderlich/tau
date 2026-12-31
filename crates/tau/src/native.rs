pub use crate::hir::FunctionSignature;
pub use crate::vm::NativeFn;
use crate::{
    hir::Type,
    vm::{Heap, Value},
};

#[derive(Clone)]
pub struct Native {
    pub name: &'static str,
    pub signature: FunctionSignature<'static>,
    pub func: NativeFn,
}

pub trait Param<'h> {
    const TYPE: Type;

    fn get(value: Value, heap: &'h Heap) -> Self;
}

pub trait Return {
    const TYPE: Type;

    fn into_value(self) -> Value;
}

impl<'h> Param<'h> for i64 {
    const TYPE: Type = Type::Int;

    fn get(value: Value, _: &'h Heap) -> Self {
        unsafe { value.int }
    }
}

impl<'h> Param<'h> for bool {
    const TYPE: Type = Type::Bool;

    fn get(value: Value, _: &'h Heap) -> Self {
        unsafe { value.bool }
    }
}

impl<'h> Param<'h> for &'h str {
    const TYPE: Type = Type::Str;

    fn get(value: Value, heap: &'h Heap) -> Self {
        heap.get_str(unsafe { value.byte } as usize)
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
