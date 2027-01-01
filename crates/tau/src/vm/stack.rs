use alloc::vec::Vec;

use crate::{
    bytecode::{Function, Instruction, InstructionIndex, Program, Reg},
    hir::FunctionId,
    vm::Value,
};

#[derive(Default, Clone, Copy)]
struct Pc(usize);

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

pub struct Stack {
    buffer: Vec<Value>,
    frames: Vec<Frame>,
}

impl Stack {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            buffer: Vec::new(),
            frames: Vec::new(),
        }
    }

    pub fn push(&mut self, function: FunctionId, size: usize, dst: Reg) -> usize {
        let base = self.buffer.len();

        self.buffer.resize(base + size, Value::default());
        self.frames.push(Frame {
            function,
            pc: Pc::new(),
            base,
            dst,
        });

        base
    }

    #[must_use]
    pub const fn depth(&self) -> usize {
        self.frames.len()
    }

    #[must_use]
    fn frame(&self) -> Option<&Frame> {
        self.frames.last()
    }

    #[must_use]
    fn frame_mut(&mut self) -> Option<&mut Frame> {
        self.frames.last_mut()
    }

    pub fn next_instruction(&mut self, program: &Program) -> Option<Instruction> {
        let frame = self.frame_mut()?;

        let Function::Bytecode { instructions, .. } = program.function(frame.function) else {
            return None;
        };

        let instruction = instructions[frame.pc.index()];

        frame.pc.increment();

        Some(instruction)
    }

    pub fn jump(&mut self, target: InstructionIndex) {
        let Some(frame) = self.frame_mut() else {
            return;
        };

        frame.pc.jump(target);
    }

    #[must_use]
    fn base(&self) -> usize {
        self.frame().map_or(0, |frame| frame.base)
    }

    #[must_use]
    fn slot(&self, reg: Reg) -> usize {
        self.base() + reg.index()
    }

    #[must_use]
    pub fn read(&self, reg: Reg) -> Value {
        self.buffer[self.slot(reg)]
    }

    pub fn read_range(&self, start: Reg, end: Reg) -> &[Value] {
        &self.buffer[self.slot(start)..self.slot(end)]
    }

    #[must_use]
    pub fn read_raw(&self, reg: Reg) -> u64 {
        unsafe { self.read(reg).byte }
    }

    #[must_use]
    pub fn read_int(&self, reg: Reg) -> i64 {
        unsafe { self.read(reg).int }
    }

    #[must_use]
    pub fn read_bool(&self, reg: Reg) -> bool {
        unsafe { self.read(reg).bool }
    }

    pub fn write(&mut self, reg: Reg, value: impl Into<Value>) {
        let slot = self.slot(reg);

        self.buffer[slot] = value.into();
    }

    pub fn prepare_call(
        &mut self,
        program: &Program,
        id: FunctionId,
        src: Reg,
        args: u32,
        dst: Reg,
    ) {
        let first_arg = self.base() + src.index() + 1;
        let base = self.push(id, program.function(id).size(), dst);

        self.buffer
            .copy_within(first_arg..first_arg + args as usize, base);
    }

    fn pop(&mut self) -> Option<Frame> {
        let done = self.frames.pop()?;

        self.buffer.truncate(done.base);

        Some(done)
    }

    pub fn return_value(&mut self, src: Reg) {
        let value = self.read(src);

        let Some(frame) = self.pop() else {
            return;
        };

        self.write(frame.dst, value);
    }

    pub fn return_unit(&mut self) {
        self.pop();
    }
}
