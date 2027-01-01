use alloc::{borrow::ToOwned, boxed::Box, vec};

use crate::{
    bytecode::{Const, ConstId, Function, Instruction, InstructionIndex, Program, Reg},
    hir::{FunctionId, GlobalId},
    vm::stack::Stack,
};

mod heap;
pub use heap::Heap;

mod stack;

#[derive(Clone, Copy)]
pub union Value {
    pub byte: u64,
    pub int: i64,
    pub bool: bool,
}

impl Default for Value {
    fn default() -> Self {
        Self { byte: 0 }
    }
}

impl From<u64> for Value {
    fn from(byte: u64) -> Self {
        Value { byte }
    }
}

impl From<i64> for Value {
    fn from(int: i64) -> Self {
        Value { int }
    }
}

impl From<bool> for Value {
    fn from(bool: bool) -> Self {
        Value { bool }
    }
}

pub type NativeFn = fn(heap: &Heap, args: &mut dyn Iterator<Item = Value>) -> Value;

pub struct Vm<'p> {
    program: &'p Program,

    globals: Box<[Value]>,

    stack: Stack,
    heap: Heap,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct VmLimit(u32);

impl VmLimit {
    pub const NONE: Self = Self::new(0);

    #[must_use]
    pub const fn new(limit: u32) -> Self {
        Self(limit)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panic {
    Overflow,
    ZeroDivisor,
    NegativeExponent,
    MaxFramesExceeded,
    MaxStepsExceeded,
}

impl<'p> Vm<'p> {
    pub const MAX_FRAMES: usize = 1000;

    #[must_use]
    pub fn new(program: &'p Program) -> Self {
        Self {
            program,

            globals: vec![Value::default(); program.globals.len()].into_boxed_slice(),

            stack: Stack::new(),
            heap: Heap::new(),
        }
    }

    pub fn run(&mut self, limit: VmLimit) -> Result<(), Panic> {
        self.stack.push(
            self.program.entry,
            self.program.function(self.program.entry).size(),
            Reg(0),
        );

        let mut steps: u64 = 0;

        loop {
            if limit != VmLimit::NONE && steps > u64::from(limit.0) {
                return Err(Panic::MaxStepsExceeded);
            }

            steps += 1;

            if self.stack.depth() > Self::MAX_FRAMES {
                return Err(Panic::MaxFramesExceeded);
            }

            let Some(instruction) = self.stack.next_instruction(self.program) else {
                break;
            };

            match instruction {
                Instruction::LoadConst { id, dst } => self.load_const(id, dst),
                Instruction::LoadInt { value, dst } => {
                    self.stack.write(dst, i64::from(value));
                }
                Instruction::LoadBool { value, dst } => {
                    self.stack.write(dst, value);
                }
                Instruction::LoadFunc { id, dst } => {
                    self.stack.write(dst, id.index() as u64);
                }
                Instruction::Copy { src, dst } => {
                    self.stack.write(dst, self.stack.read(src));
                }
                Instruction::AddInt { a, b, dst } => self.add_int(a, b, dst)?,
                Instruction::SubInt { a, b, dst } => self.sub_int(a, b, dst)?,
                Instruction::MulInt { a, b, dst } => self.mul_int(a, b, dst)?,
                Instruction::DivInt { a, b, dst } => self.div_int(a, b, dst)?,
                Instruction::ModInt { a, b, dst } => self.mod_int(a, b, dst)?,
                Instruction::PowInt { a, b, dst } => self.pow_int(a, b, dst)?,
                Instruction::NegInt { src, dst } => self.neg_int(src, dst)?,
                Instruction::ConcatStr { a, b, dst } => {
                    let whole = self.read_str(a).to_owned() + self.read_str(b);
                    let offset = self.heap.alloc_str(&whole);

                    self.stack.write(dst, offset as u64);
                }
                Instruction::EqInt { a, b, dst } => {
                    let (a, b) = (self.stack.read_int(a), self.stack.read_int(b));

                    self.stack.write(dst, a == b);
                }
                Instruction::LtInt { a, b, dst } => {
                    let (a, b) = (self.stack.read_int(a), self.stack.read_int(b));

                    self.stack.write(dst, a < b);
                }
                Instruction::LeInt { a, b, dst } => {
                    let (a, b) = (self.stack.read_int(a), self.stack.read_int(b));

                    self.stack.write(dst, a <= b);
                }
                Instruction::EqBool { a, b, dst } => {
                    let (a, b) = (self.stack.read_bool(a), self.stack.read_bool(b));

                    self.stack.write(dst, a == b);
                }
                Instruction::EqStr { a, b, dst } => {
                    let (a, b) = (self.read_str(a), self.read_str(b));

                    self.stack.write(dst, a == b);
                }
                Instruction::NotBool { src, dst } => {
                    let value = !self.stack.read_bool(src);

                    self.stack.write(dst, value);
                }
                Instruction::Call { src, args, dst } => self.call(src, args, dst),
                Instruction::GetGlobal { id, dst } => self.get_global(id, dst),
                Instruction::StoreGlobal { src, id } => self.store_global(src, id),
                Instruction::Jump { target } => self.jump(target),
                Instruction::JumpIfTrue { cond, target } => self.jump_if_true(cond, target),
                Instruction::JumpIfFalse { cond, target } => self.jump_if_false(cond, target),
                Instruction::Return { src } => self.return_value(src),
                Instruction::ReturnUnit => self.return_unit(),
            }
        }

        Ok(())
    }

    fn read_str(&self, reg: Reg) -> &str {
        self.heap.get_str(self.stack.read_raw(reg) as usize)
    }

    fn tac(
        &mut self,
        a: Reg,
        b: Reg,
        dst: Reg,
        op: impl Fn(i64, i64) -> Option<i64>,
    ) -> Option<()> {
        let (a, b) = (self.stack.read_int(a), self.stack.read_int(b));

        self.stack.write(dst, op(a, b)?);

        Some(())
    }

    fn load_const(&mut self, id: ConstId, dst: Reg) {
        let value = match &self.program.consts[id.index()] {
            &Const::Integer(int) => Value { int },
            Const::String(string) => Value {
                byte: self.heap.alloc_str(string) as u64,
            },
        };

        self.stack.write(dst, value);
    }

    fn add_int(&mut self, a: Reg, b: Reg, dst: Reg) -> Result<(), Panic> {
        self.tac(a, b, dst, i64::checked_add)
            .ok_or(Panic::Overflow)?;

        Ok(())
    }

    fn sub_int(&mut self, a: Reg, b: Reg, dst: Reg) -> Result<(), Panic> {
        self.tac(a, b, dst, i64::checked_sub)
            .ok_or(Panic::Overflow)?;

        Ok(())
    }

    fn mul_int(&mut self, a: Reg, b: Reg, dst: Reg) -> Result<(), Panic> {
        self.tac(a, b, dst, i64::checked_mul)
            .ok_or(Panic::Overflow)?;

        Ok(())
    }

    fn div_int(&mut self, a: Reg, b: Reg, dst: Reg) -> Result<(), Panic> {
        let (dividend, divisor) = (self.stack.read_int(a), self.stack.read_int(b));

        if divisor == 0 {
            return Err(Panic::ZeroDivisor);
        }

        self.stack
            .write(dst, dividend.checked_div(divisor).ok_or(Panic::Overflow)?);

        Ok(())
    }

    fn mod_int(&mut self, a: Reg, b: Reg, dst: Reg) -> Result<(), Panic> {
        let (dividend, divisor) = (self.stack.read_int(a), self.stack.read_int(b));

        if divisor == 0 {
            return Err(Panic::ZeroDivisor);
        }

        self.stack
            .write(dst, dividend.checked_rem(divisor).ok_or(Panic::Overflow)?);

        Ok(())
    }

    fn pow_int(&mut self, a: Reg, b: Reg, dst: Reg) -> Result<(), Panic> {
        let (base, exponent) = (self.stack.read_int(a), self.stack.read_int(b));

        if exponent < 0 {
            return Err(Panic::NegativeExponent);
        }

        let exponent = u32::try_from(exponent).map_err(|_| Panic::Overflow)?;

        self.stack
            .write(dst, base.checked_pow(exponent).ok_or(Panic::Overflow)?);

        Ok(())
    }

    fn neg_int(&mut self, src: Reg, dst: Reg) -> Result<(), Panic> {
        self.stack.write(
            dst,
            self.stack
                .read_int(src)
                .checked_neg()
                .ok_or(Panic::Overflow)?,
        );

        Ok(())
    }

    fn call(&mut self, src: Reg, args: u32, dst: Reg) {
        let id = FunctionId::new(self.stack.read_raw(src) as u32);

        let function = self.program.function(id);

        match function {
            Function::Native { func, .. } => self.stack.write(
                dst,
                func(
                    &self.heap,
                    &mut (0..args).map(|arg| self.stack.read(Reg(src.0 + arg + 1))),
                ),
            ),
            Function::Bytecode { .. } => self.stack.prepare_call(self.program, id, src, args, dst),
        }
    }

    fn get_global(&mut self, id: GlobalId, dst: Reg) {
        self.stack.write(dst, self.globals[id.index()]);
    }

    fn store_global(&mut self, src: Reg, id: GlobalId) {
        let value = self.stack.read(src);

        self.globals[id.index()] = value;
    }

    fn jump(&mut self, target: InstructionIndex) {
        self.stack.jump(target);
    }

    fn jump_if_true(&mut self, cond: Reg, target: InstructionIndex) {
        if !self.stack.read_bool(cond) {
            return;
        }

        self.stack.jump(target);
    }

    fn jump_if_false(&mut self, cond: Reg, target: InstructionIndex) {
        if self.stack.read_bool(cond) {
            return;
        }

        self.stack.jump(target);
    }

    fn return_value(&mut self, src: Reg) {
        self.stack.return_value(src);
    }

    fn return_unit(&mut self) {
        self.stack.return_unit();
    }
}
