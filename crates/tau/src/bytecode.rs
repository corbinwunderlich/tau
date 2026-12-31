use core::fmt;

use alloc::boxed::Box;

use crate::{
    ast::Dump,
    hir::{FunctionId, GlobalId, LocalId, NativeId},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Type {
    Unit,
    Int,
    Bool,
    Str,
    Fn(FunctionId),
    NativeFn(NativeId),
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unit => write!(f, "Unit"),
            Self::Int => write!(f, "Int"),
            Self::Bool => write!(f, "Bool"),
            Self::Str => write!(f, "Str"),
            Self::Fn(id) => write!(f, "Fn#f{}", id.index()),
            Self::NativeFn(id) => write!(f, "Fn#n{}", id.index()),
        }
    }
}

pub struct Program {
    pub consts: Box<[Const]>,
    pub globals: Box<[Type]>,

    pub natives: Box<[Native]>,
    pub functions: Box<[Function]>,
    pub entry: FunctionId,
}

impl Program {
    #[must_use]
    pub const fn function(&self, id: FunctionId) -> &Function {
        &self.functions[id.index()]
    }
}

impl fmt::Display for Dump<'_, Program> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.node.consts.is_empty() {
            writeln!(f, "consts:")?;

            for (id, constant) in self.node.consts.iter().enumerate() {
                writeln!(f, "\tc{id} = {constant}")?;
            }

            writeln!(f)?;
        }

        if !self.node.globals.is_empty() {
            writeln!(f, "globals:")?;

            for (id, global) in self.node.globals.iter().enumerate() {
                writeln!(f, "\t g{id}: {global}")?;
            }

            writeln!(f)?;
        }

        for (id, native) in self.node.natives.iter().enumerate() {
            writeln!(f, "func n{id} {}", Dump::new(native, self.pool))?;
        }

        for (id, function) in self.node.functions.iter().enumerate() {
            writeln!(f, "func f{id} {}", Dump::new(function, self.pool))?;
        }

        Ok(())
    }
}

pub enum Const {
    Integer(i64),
    String(Box<str>),
}

impl fmt::Display for Const {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Integer(value) => write!(f, "Int {value}"),
            Self::String(value) => write!(f, "Str {value:?}"),
        }
    }
}

pub struct Native {
    pub name: &'static str,
    pub params: u32,
    pub ret: Type,
}

impl fmt::Display for Native {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}(", self.name)?;

        for param in 0..self.params {
            write!(f, "r{param},")?;
        }

        writeln!(f, ") {}", self.ret)
    }
}

pub struct Function {
    pub name: Box<str>,
    pub params: u32,
    pub ret: Type,
    pub regs: u32,
    pub instructions: Box<[Instruction]>,
}

impl Function {
    #[must_use]
    pub const fn size(&self) -> usize {
        self.regs as usize
    }
}

impl fmt::Display for Function {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}(", self.name)?;

        for reg in 0..self.params {
            write!(f, "r{reg},")?;
        }

        writeln!(f, ") {}", self.ret)?;

        writeln!(f, "\tregs:")?;

        for reg in self.params..self.regs {
            writeln!(f, "\t\tr{reg}")?;
        }

        for (index, instruction) in self.instructions.iter().enumerate() {
            writeln!(f, "\t{index}: {instruction}")?;
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reg(pub u32);

impl Reg {
    #[must_use]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

impl From<LocalId> for Reg {
    fn from(id: LocalId) -> Self {
        Self(id.index() as u32)
    }
}

impl fmt::Display for Reg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "r{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConstId(u32);

impl ConstId {
    #[must_use]
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    #[must_use]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

impl fmt::Display for ConstId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "c{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstructionIndex(u32);

impl InstructionIndex {
    pub const PENDING: Self = Self::new(u32::MAX);

    #[must_use]
    pub const fn new(index: u32) -> Self {
        Self(index)
    }

    #[must_use]
    pub const fn index(&self) -> usize {
        self.0 as usize
    }
}

impl fmt::Display for InstructionIndex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "@{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    LoadConst { id: ConstId, dst: Reg },
    LoadInt { value: i16, dst: Reg },
    LoadBool { value: bool, dst: Reg },
    LoadFunc { id: FunctionId, dst: Reg },
    LoadNative { id: NativeId, dst: Reg },
    Copy { src: Reg, dst: Reg },

    AddInt { a: Reg, b: Reg, dst: Reg },
    SubInt { a: Reg, b: Reg, dst: Reg },
    MulInt { a: Reg, b: Reg, dst: Reg },
    DivInt { a: Reg, b: Reg, dst: Reg },
    ModInt { a: Reg, b: Reg, dst: Reg },
    PowInt { a: Reg, b: Reg, dst: Reg },
    NegInt { src: Reg, dst: Reg },

    ConcatStr { a: Reg, b: Reg, dst: Reg },

    EqInt { a: Reg, b: Reg, dst: Reg },
    LtInt { a: Reg, b: Reg, dst: Reg },
    LeInt { a: Reg, b: Reg, dst: Reg },
    EqBool { a: Reg, b: Reg, dst: Reg },
    EqStr { a: Reg, b: Reg, dst: Reg },
    NotBool { src: Reg, dst: Reg },

    Call { src: Reg, args: u32, dst: Reg },
    CallNative { src: Reg, args: u32, dst: Reg },

    GetGlobal { id: GlobalId, dst: Reg },
    StoreGlobal { src: Reg, id: GlobalId },

    Jump { target: InstructionIndex },
    JumpIfTrue { cond: Reg, target: InstructionIndex },
    JumpIfFalse { cond: Reg, target: InstructionIndex },
    Return { src: Reg },
    ReturnUnit,
}

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LoadConst { id, dst } => write!(f, "{dst} = load_const {id}"),
            Self::LoadInt { value, dst } => write!(f, "{dst} = load_int {value}"),
            Self::LoadBool { value, dst } => write!(f, "{dst} = load_bool {value}"),
            Self::LoadFunc { id, dst } => write!(f, "{dst} = load_func f{}", id.index()),
            Self::LoadNative { id, dst } => write!(f, "{dst} = load_native n{}", id.index()),
            Self::Copy { src, dst } => write!(f, "{dst} = copy {src}"),

            Self::AddInt { a, b, dst } => write!(f, "{dst} = add.int {a}, {b}"),
            Self::SubInt { a, b, dst } => write!(f, "{dst} = sub.int {a}, {b}"),
            Self::MulInt { a, b, dst } => write!(f, "{dst} = mul.int {a}, {b}"),
            Self::DivInt { a, b, dst } => write!(f, "{dst} = div.int {a}, {b}"),
            Self::ModInt { a, b, dst } => write!(f, "{dst} = mod.int {a}, {b}"),
            Self::PowInt { a, b, dst } => write!(f, "{dst} = pow.int {a}, {b}"),
            Self::NegInt { src, dst } => write!(f, "{dst} = neg.int {src}"),

            Self::ConcatStr { a, b, dst } => write!(f, "{dst} = concat.str {a}, {b}"),

            Self::EqInt { a, b, dst } => write!(f, "{dst} = eq.int {a}, {b}"),
            Self::LtInt { a, b, dst } => write!(f, "{dst} = lt.int {a}, {b}"),
            Self::LeInt { a, b, dst } => write!(f, "{dst} = le.int {a}, {b}"),
            Self::EqBool { a, b, dst } => write!(f, "{dst} = eq.bool {a}, {b}"),
            Self::EqStr { a, b, dst } => write!(f, "{dst} = eq.str {a}, {b}"),
            Self::NotBool { src, dst } => write!(f, "{dst} = not.bool {src}"),

            Self::Call { src, args, dst } => {
                write!(f, "{dst} = call {src}(")?;

                for arg in (1..=*args).map(|reg| Reg(src.0 + reg)) {
                    write!(f, "{arg},")?;
                }

                f.write_str(")")
            }
            Self::CallNative { src, args, dst } => {
                write!(f, "{dst} = call.native {src}(")?;

                for arg in (1..=*args).map(|reg| Reg(src.0 + reg)) {
                    write!(f, "{arg},")?;
                }

                f.write_str(")")
            }

            Self::GetGlobal { id, dst } => write!(f, "{dst} = get_global g{}", id.index()),
            Self::StoreGlobal { src, id } => write!(f, "store_global g{}, {src}", id.index()),

            Self::Jump { target } => write!(f, "jump {target}"),
            Self::JumpIfTrue { cond, target } => write!(f, "jump_if_true {cond}, {target}"),
            Self::JumpIfFalse { cond, target } => write!(f, "jump_if_false {cond}, {target}"),
            Self::Return { src } => write!(f, "return {src}"),
            Self::ReturnUnit => write!(f, "return_unit"),
        }
    }
}
