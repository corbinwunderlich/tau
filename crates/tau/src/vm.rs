use alloc::{boxed::Box, vec, vec::Vec};
use core::{ops::Range, ptr};

use crate::{
    bytecode::{Const, ConstId, Function, Instruction, InstructionIndex, Program, Reg, Size, Type},
    hir::{FunctionId, GlobalId},
};

pub struct Vm<'p> {
    program: &'p Program,
    stack: Vec<u8>,
    frames: Vec<Frame>,
    globals: Box<[u8]>,
}

#[derive(Default, Clone, Copy)]
pub struct Pc(usize);

impl Pc {
    #[must_use]
    pub const fn new() -> Self {
        Self(0)
    }

    #[must_use]
    pub const fn index(self) -> usize {
        self.0
    }

    pub const fn increment(&mut self) {
        self.0 += 1;
    }

    pub const fn jump(&mut self, index: InstructionIndex) {
        self.0 = index.index();
    }
}

struct Frame {
    function: FunctionId,
    pc: Pc,
    base: usize,
    dst: Reg,
}

#[derive(Debug)]
pub enum Panic {
    Overflow,
    Underflow,
    ZeroDivisor,
    NegativeExponent,
    MaxFramesExceeded,
}

impl<'p> Vm<'p> {
    #[must_use]
    pub fn new(program: &'p Program) -> Self {
        Self {
            program,
            stack: Vec::new(),
            frames: Vec::new(),
            globals: vec![
                0;
                program
                    .globals
                    .iter()
                    .map(|global| global.size().0 as usize)
                    .sum()
            ]
            .into_boxed_slice(),
        }
    }

    pub fn run(&mut self) -> Result<(), Panic> {
        const MAX_FRAMES: usize = 1000;

        self.enter_frame(self.program.entry, Reg(0));

        loop {
            if self.frames.len() > MAX_FRAMES {
                return Err(Panic::MaxFramesExceeded);
            }

            let Some(frame) = self.frames.last_mut() else {
                break;
            };

            let instruction =
                self.program.functions[frame.function.index()].instructions[frame.pc.index()];

            frame.pc.increment();

            match instruction {
                Instruction::LoadConst { id, dst } => self.load_const(id, dst),
                Instruction::LoadInt { value, dst } => {
                    self.write_bytes(dst, &i64::from(value).to_ne_bytes());
                }
                Instruction::LoadBool { value, dst } => {
                    self.write_bytes(dst, &[u8::from(value)]);
                }
                Instruction::LoadFunc { id, dst } => {
                    self.write_bytes(dst, &id.index().to_ne_bytes());
                }
                Instruction::Copy { src, dst } => {
                    let (src, dst) = (self.byte_range(src), self.byte_range(dst));

                    self.stack.copy_within(src, dst.start);
                }
                Instruction::AddInt { a, b, dst } => self
                    .tac(a, b, dst, i64::checked_add)
                    .ok_or(Panic::Overflow)?,
                Instruction::SubInt { a, b, dst } => self
                    .tac(a, b, dst, i64::checked_sub)
                    .ok_or(Panic::Underflow)?,
                Instruction::MulInt { a, b, dst } => self
                    .tac(a, b, dst, i64::checked_mul)
                    .ok_or(Panic::Overflow)?,
                Instruction::DivInt { a, b, dst } => self
                    .tac(a, b, dst, i64::checked_div)
                    .ok_or(Panic::ZeroDivisor)?,
                Instruction::ModInt { a, b, dst } => self
                    .tac(a, b, dst, i64::checked_rem)
                    .ok_or(Panic::ZeroDivisor)?,
                Instruction::PowInt { a, b, dst } => self
                    .tac(a, b, dst, |a, b| Some(a.pow(b.try_into().ok()?)))
                    .ok_or(Panic::NegativeExponent)?,
                Instruction::NegInt { src, dst } => {
                    let value = self.read_int(src).wrapping_neg();

                    self.write_bytes(dst, &value.to_ne_bytes());
                }
                Instruction::ConcatStr { a, b, dst } => todo!("No GC yet"),
                Instruction::EqInt { a, b, dst } => {
                    let (a, b) = (self.read_int(a), self.read_int(b));

                    self.write_bytes(dst, &[u8::from(a == b)]);
                }
                Instruction::LtInt { a, b, dst } => {
                    let (a, b) = (self.read_int(a), self.read_int(b));

                    self.write_bytes(dst, &[u8::from(a < b)]);
                }
                Instruction::LeInt { a, b, dst } => {
                    let (a, b) = (self.read_int(a), self.read_int(b));

                    self.write_bytes(dst, &[u8::from(a <= b)]);
                }
                Instruction::EqBool { a, b, dst } => {
                    let (a, b) = (self.read_bool(a), self.read_bool(b));

                    self.write_bytes(dst, &[u8::from(a == b)]);
                }
                Instruction::EqStr { a, b, dst } => {
                    let (a, b) = (self.read_str(a), self.read_str(b));

                    self.write_bytes(dst, &[u8::from(unsafe { *a == *b })]);
                }
                Instruction::NotBool { src, dst } => {
                    let value = !self.read_bool(src);

                    self.write_bytes(dst, &[u8::from(value)]);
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

    fn enter_frame(&mut self, function: FunctionId, dst: Reg) -> usize {
        let base = self.stack.len();
        let size = self.program.functions[function.index()]
            .regs
            .iter()
            .fold(0, |size, next_size| {
                size + (next_size.0 as usize).next_multiple_of(8)
            });

        self.stack.resize(base + size, 0);
        self.frames.push(Frame {
            function,
            pc: Pc::new(),
            base,
            dst,
        });

        base
    }

    fn current_function(&self) -> &Function {
        &self.program.functions[self.frames.last().map_or(0, |frame| frame.function.index())]
    }

    fn map_reg(&self, reg: Reg) -> usize {
        self.current_function()
            .regs
            .iter()
            .take(reg.index())
            .map(|&Size(size)| size as usize)
            .sum()
    }

    fn map_global(&self, id: GlobalId) -> usize {
        self.program
            .globals
            .iter()
            .take(id.index())
            .map(|ty| ty.size().0 as usize)
            .sum()
    }

    fn byte_range(&self, reg: Reg) -> Range<usize> {
        let start = self.map_reg(reg);
        let size = self.current_function().regs[reg.index()].0 as usize;

        start..start + size
    }

    fn read_int(&self, reg: Reg) -> i64 {
        let bytes = self.stack[self.byte_range(reg)]
            .try_into()
            .expect("range must be 8 bytes");

        i64::from_ne_bytes(bytes)
    }

    fn read_bool(&self, reg: Reg) -> bool {
        let byte: u8 = self.stack[self.byte_range(reg)][0];

        byte != 0
    }

    fn read_str(&self, reg: Reg) -> *const str {
        let (ptr, len) = self.stack[self.byte_range(reg)].split_at(size_of::<usize>());

        let ptr = usize::from_ne_bytes(ptr.try_into().expect("ptr must be 8 bytes")) as *const u8;
        let len = usize::from_ne_bytes(len.try_into().expect("len must be 8 bytes"));

        ptr::slice_from_raw_parts(ptr, len) as *const str
    }

    fn write_bytes(&mut self, reg: Reg, bytes: &[u8]) {
        let range = self.byte_range(reg);

        self.stack[range].copy_from_slice(bytes);
    }

    fn tac(
        &mut self,
        a: Reg,
        b: Reg,
        dst: Reg,
        op: impl Fn(i64, i64) -> Option<i64>,
    ) -> Option<()> {
        let (a, b) = (self.read_int(a), self.read_int(b));

        self.write_bytes(dst, &op(a, b)?.to_ne_bytes());

        Some(())
    }

    fn load_const(&mut self, id: ConstId, dst: Reg) {
        let range = self.byte_range(dst);
        let dst = &mut self.stack[range];

        match &self.program.consts[id.index()] {
            Const::Integer(value) => dst.copy_from_slice(&value.to_ne_bytes()),
            Const::String(string) => {
                let (ptr, len) = dst.split_at_mut(size_of::<usize>());

                ptr.copy_from_slice(&string.as_ptr().expose_provenance().to_ne_bytes());
                len.copy_from_slice(&string.len().to_ne_bytes());
            }
        }
    }

    fn call(&mut self, src: Reg, args: u32, dst: Reg) {
        let callee = FunctionId::new({
            let bytes = self.stack[self.byte_range(src)]
                .try_into()
                .expect("range must be 8 bytes");

            usize::from_ne_bytes(bytes) as u32
        });

        let first_arg = self.frames.last().map_or(0, |frame| frame.base);
        let base = self.enter_frame(callee, dst);

        for i in 0..args {
            self.stack[base + i as usize] = self.stack[first_arg + i as usize];
        }
    }

    fn get_global(&mut self, id: GlobalId, dst: Reg) {
        let global = &self.globals[self.map_global(id)..]
            [..self.program.globals[id.index()].size().0 as usize]
            .to_vec();

        self.write_bytes(dst, global);
    }

    fn store_global(&mut self, src: Reg, id: GlobalId) {
        let data: &[u8] = match self.program.globals[id.index()] {
            Type::Unit => unreachable!("globals cannot have type Unit"),
            Type::Int => &self.read_int(src).to_ne_bytes(),
            Type::Bool => &[u8::from(self.read_bool(src))],
            Type::Str => {
                let ptr = self.read_str(src) as *const [u8];
                let (addr, len) = (
                    ptr.expose_provenance().to_ne_bytes(),
                    ptr.len().to_ne_bytes(),
                );

                &[
                    addr[0], addr[1], addr[2], addr[3], addr[4], addr[5], addr[6], addr[7], len[0],
                    len[1], len[2], len[3], len[4], len[5], len[6], len[7],
                ]
            }
            Type::Fn(id) => &id.index().to_ne_bytes(),
        };

        let global = self.map_global(id);

        self.globals[global..][..self.program.globals[id.index()].size().0 as usize]
            .copy_from_slice(data);
    }

    fn jump(&mut self, target: InstructionIndex) {
        let Some(frame) = self.frames.last_mut() else {
            return;
        };

        frame.pc.jump(target);
    }

    fn jump_if_true(&mut self, cond: Reg, target: InstructionIndex) {
        if !self.read_bool(cond) {
            return;
        }

        let Some(frame) = self.frames.last_mut() else {
            return;
        };

        frame.pc.jump(target);
    }

    fn jump_if_false(&mut self, cond: Reg, target: InstructionIndex) {
        if self.read_bool(cond) {
            return;
        }

        let Some(frame) = self.frames.last_mut() else {
            return;
        };

        frame.pc.jump(target);
    }

    fn return_value(&mut self, src: Reg) {
        let bytes = &self.stack[self.byte_range(src)].to_vec();

        let Some(done) = self.frames.pop() else {
            return;
        };

        self.stack.truncate(done.base);

        let Some(caller) = self.frames.last() else {
            return;
        };

        self.stack[caller.base + done.dst.index()..]
            [..self.program.functions[done.function.index()].ret.size().0 as usize]
            .copy_from_slice(bytes);
    }

    fn return_unit(&mut self) {
        let Some(done) = self.frames.pop() else {
            return;
        };

        self.stack.truncate(done.base);
    }
}
