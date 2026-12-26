use alloc::{boxed::Box, vec::Vec};
use core::mem;

use crate::{
    bytecode::{self, Const, ConstId, Instruction, InstructionIndex, Reg},
    hir::{self, FunctionId, GlobalId, Ty},
    lexer::pool::{self, Pool},
    source::Spanned,
};

pub struct Emitter<'a> {
    hir: &'a hir::Program<'a>,
    pool: &'a Pool<pool::Resolved<'a>>,

    consts: Vec<Const>,

    regs: Vec<bytecode::Type>,
    instructions: Vec<Instruction>,

    free: Vec<Reg>,
    locals: u32,
}

#[must_use]
#[derive(Clone, Copy)]
struct UnpatchedJump(InstructionIndex);

impl<'a> Emitter<'a> {
    #[must_use]
    pub const fn new(hir: &'a hir::Program<'a>, pool: &'a Pool<pool::Resolved<'a>>) -> Self {
        Self {
            hir,
            pool,

            consts: Vec::new(),

            regs: Vec::new(),
            instructions: Vec::new(),

            free: Vec::new(),
            locals: 0,
        }
    }

    #[must_use]
    pub fn emit(mut self) -> bytecode::Program {
        bytecode::Program {
            globals: self
                .hir
                .globals
                .iter()
                .map(|global| Self::emit_ty(global.ty()))
                .collect(),
            functions: self
                .hir
                .functions
                .iter()
                .map(|function| {
                    self.free.clear();
                    self.locals = function.locals.len() as u32;

                    self.regs.extend(
                        function
                            .locals
                            .iter()
                            .map(|local| Self::emit_ty(local.ty())),
                    );

                    let value = self.emit_block(&function.body);

                    match (function.body.ty(), value) {
                        (hir::Type::Never, _) => {}
                        (_, Some(src)) if function.signature.ret != hir::Type::Unit => {
                            self.instructions.push(Instruction::Return { src });
                        }
                        _ => {
                            self.instructions.push(Instruction::ReturnUnit);
                        }
                    }

                    bytecode::Function {
                        name: self.pool.resolve(function.name).into(),
                        params: function.signature.params.len() as u32,
                        ret: Self::emit_ty(function.signature.ret),
                        regs: mem::take(&mut self.regs).into_boxed_slice(),
                        instructions: mem::take(&mut self.instructions).into_boxed_slice(),
                    }
                })
                .collect(),
            entry: self.hir.entry,

            consts: self.consts.into_boxed_slice(),
        }
    }

    const fn next_index(&self) -> InstructionIndex {
        InstructionIndex::new(self.instructions.len() as u32)
    }

    fn alloc_const(&mut self, constant: Const) -> ConstId {
        self.consts
            .iter()
            .enumerate()
            .find_map(|(i, duplicate)| (*duplicate == constant).then_some(ConstId::new(i as u32)))
            .unwrap_or_else(|| {
                let id = ConstId::new(self.consts.len() as u32);
                self.consts.push(constant);

                id
            })
    }

    fn alloc_reg(&mut self, ty: bytecode::Type) -> Reg {
        if let Some(i) = self
            .free
            .iter()
            .rposition(|&Reg(reg)| self.regs[reg as usize] == ty)
        {
            return self.free.swap_remove(i);
        }

        let reg = Reg(self.regs.len() as u32);
        self.regs.push(ty);

        reg
    }

    fn free_reg(&mut self, reg: Reg) {
        if reg.0 < self.locals {
            return;
        }

        self.free.push(reg);
    }

    fn emit_jump(&mut self, instruction: Instruction) -> UnpatchedJump {
        let index = self.next_index();
        self.instructions.push(instruction);

        UnpatchedJump(index)
    }

    fn patch_jump(&mut self, jump: UnpatchedJump) {
        let index = self.next_index();

        match &mut self.instructions[jump.0.index()] {
            Instruction::Jump { target }
            | Instruction::JumpIfTrue { cond: _, target }
            | Instruction::JumpIfFalse { cond: _, target } => *target = index,
            _ => {}
        }
    }

    fn emit_ty(ty: hir::Type) -> bytecode::Type {
        match ty {
            hir::Type::Unit => bytecode::Type::Unit,
            hir::Type::Int => bytecode::Type::Int,
            hir::Type::Bool => bytecode::Type::Bool,
            hir::Type::Str => bytecode::Type::Str,
            hir::Type::Fn(id) => bytecode::Type::Fn(id),
            hir::Type::Never | hir::Type::Error => {
                unreachable!("no register can have type {ty:?}")
            }
        }
    }

    fn emit_stmt(&mut self, stmt: &hir::Stmt) -> Option<Reg> {
        match stmt {
            hir::Stmt::Var(var) => {
                self.emit_var_decl(var);

                None
            }
            hir::Stmt::Assign(assign) => {
                self.emit_assign(assign);

                None
            }
            hir::Stmt::Expr(expr) => Some(self.emit_expr(expr)),
        }
    }

    fn emit_var_decl(&mut self, var: &hir::VarDecl) {
        let src = self.emit_expr(var.init);
        let dst = var.id.into();

        self.instructions.push(Instruction::Copy { src, dst });
        self.free_reg(src);
    }

    fn emit_assign(&mut self, assign: &hir::Assign) {
        let src = self.emit_expr(assign.value);
        let dst = self.emit_location_get(assign.target.into_inner(), Self::emit_ty(assign.ty));

        self.instructions.push(Instruction::Copy { src, dst });
        self.free_reg(src);

        self.emit_location_store(assign.target.into_inner(), dst);
    }

    fn emit_location_get(&mut self, location: hir::Location, ty: bytecode::Type) -> Reg {
        match location {
            hir::Location::Local(id) => id.into(),
            hir::Location::Global(id) => {
                let dst = self.alloc_reg(ty);
                self.instructions.push(Instruction::GetGlobal { id, dst });

                dst
            }
            hir::Location::Error => {
                unreachable!("no register can be an error location")
            }
        }
    }

    fn emit_location_store(&mut self, location: hir::Location, src: Reg) {
        match location {
            hir::Location::Local(_) | hir::Location::Error => {}
            hir::Location::Global(id) => {
                self.instructions.push(Instruction::StoreGlobal { src, id });
            }
        }
    }

    fn emit_expr(&mut self, expr: &hir::Expr) -> Reg {
        match expr {
            hir::Expr::If(node) => Some(self.emit_if(node)),
            hir::Expr::While(node) => {
                self.emit_while(node);

                None
            }
            hir::Expr::Block(block) => self.emit_block(block),
            &hir::Expr::Logical(op, operands) => Some(self.emit_logical(op, operands)),
            &hir::Expr::Unary(op, expr) => Some(self.emit_unary(op, expr)),
            hir::Expr::IntComparison(chain) => Some(self.emit_int_comparison(chain)),
            hir::Expr::BoolComparison(chain) => Some(self.emit_bool_comparison(chain)),
            hir::Expr::StrComparison(chain) => Some(self.emit_str_comparison(chain)),
            hir::Expr::Sum(chain) => Some(self.emit_sum(chain)),
            hir::Expr::Concat(strings) => Some(self.emit_concat(strings)),
            hir::Expr::Product(chain) => Some(self.emit_product(chain)),
            hir::Expr::Power(operands) => Some(self.emit_power(operands)),
            hir::Expr::Call(call) => Some(self.emit_call(call)),
            &hir::Expr::Local(id) => Some(id.into()),
            &hir::Expr::Global(id) => Some(self.emit_global(id)),
            &hir::Expr::Function(id) => Some(self.emit_function(id)),
            &hir::Expr::String(index) => Some(self.emit_string(index)),
            &hir::Expr::Integer(value) => Some(self.emit_integer(value)),
            &hir::Expr::Bool(value) => Some(self.emit_bool(value)),
            hir::Expr::Error => unreachable!("no expression can be an error"),
        }
        .unwrap_or_else(|| self.alloc_reg(bytecode::Type::Unit))
    }

    fn emit_if(&mut self, node: &hir::If) -> Reg {
        let dst = self.alloc_reg(match node.ty() {
            hir::Type::Never => bytecode::Type::Unit,
            ty => Self::emit_ty(ty),
        });

        let branch_dst = match node.ty() {
            hir::Type::Unit | hir::Type::Never => None,
            _ => Some(dst),
        };

        let mut exits = Vec::new();

        for branch in node.branches {
            let exit = self.emit_branch(branch, branch_dst);

            exits.push(exit);
        }

        if let Some(block) = node.else_block {
            self.emit_arm(block, branch_dst);
        }

        for exit in exits {
            self.patch_jump(exit);
        }

        dst
    }

    fn emit_branch(&mut self, branch: &hir::Branch, dst: Option<Reg>) -> UnpatchedJump {
        let cond = self.emit_expr(&branch.cond);
        let skip = self.emit_jump(Instruction::JumpIfFalse {
            cond,
            target: InstructionIndex::new(0),
        });

        self.free_reg(cond);

        self.emit_arm(&branch.body, dst);

        let exit = self.emit_jump(Instruction::Jump {
            target: InstructionIndex::new(0),
        });

        self.patch_jump(skip);

        exit
    }

    fn emit_arm(&mut self, body: &hir::Block, dst: Option<Reg>) {
        let src = self.emit_block(body);

        let Some(src) = src else {
            return;
        };

        if let Some(dst) = dst {
            self.instructions.push(Instruction::Copy { src, dst });
        }

        self.free_reg(src);
    }

    fn emit_while(&mut self, node: &hir::While) {
        let start = self.next_index();

        let cond = self.emit_expr(&node.cond);

        let exit = self.emit_jump(Instruction::JumpIfFalse {
            cond,
            target: InstructionIndex::PENDING,
        });

        self.free_reg(cond);

        self.emit_block(&node.body);
        self.instructions.push(Instruction::Jump { target: start });

        self.patch_jump(exit);
    }

    fn emit_block(&mut self, block: &hir::Block) -> Option<Reg> {
        for stmt in &block.stmts[..block.stmts.len().saturating_sub(1)] {
            let Some(reg) = self.emit_stmt(stmt) else {
                continue;
            };

            self.free_reg(reg);
        }

        let last = block.stmts.last().and_then(|stmt| self.emit_stmt(stmt));

        let dst = block.ret.is_none().then_some(last).flatten();

        let Some(ret) = &block.ret else {
            return dst;
        };

        if let Some(reg) = last {
            self.free_reg(reg);
        }

        let instruction = match ret {
            hir::Return { value: None } => Instruction::ReturnUnit,
            hir::Return { value: Some(value) } if value.ty() == hir::Type::Unit => {
                let value = self.emit_expr(value);
                self.free_reg(value);

                Instruction::ReturnUnit
            }
            hir::Return { value: Some(value) } => Instruction::Return {
                src: self.emit_expr(value),
            },
        };

        self.instructions.push(instruction);

        if let Instruction::Return { src } = instruction {
            self.free_reg(src);
        }

        None
    }

    fn emit_logical(&mut self, op: hir::op::Logical, operands: &[Spanned<hir::Expr>]) -> Reg {
        let dst = self.alloc_reg(bytecode::Type::Bool);

        {
            let src = self.emit_expr(&operands[0]);

            self.instructions.push(Instruction::Copy { src, dst });
            self.free_reg(src);
        }

        let exits: Box<_> = operands
            .iter()
            .skip(1)
            .map(|operand| {
                let target = InstructionIndex::PENDING;

                let exit = self.emit_jump(match op {
                    hir::op::Logical::And => Instruction::JumpIfFalse { cond: dst, target },
                    hir::op::Logical::Or => Instruction::JumpIfTrue { cond: dst, target },
                });

                let src = self.emit_expr(operand);

                self.instructions.push(Instruction::Copy { src, dst });
                self.free_reg(src);

                exit
            })
            .collect();

        for exit in exits {
            self.patch_jump(exit);
        }

        dst
    }

    fn emit_unary(&mut self, op: hir::op::Unary, expr: &hir::Expr) -> Reg {
        let src = self.emit_expr(expr);

        let dst = self.alloc_reg(match op {
            hir::op::Unary::Not => bytecode::Type::Bool,
            hir::op::Unary::Neg => bytecode::Type::Int,
        });

        self.instructions.push(match op {
            hir::op::Unary::Not => Instruction::NotBool { src, dst },
            hir::op::Unary::Neg => Instruction::NegInt { src, dst },
        });

        self.free_reg(src);

        dst
    }

    fn emit_int_comparison(&mut self, chain: &hir::Chain<hir::op::IntComparison>) -> Reg {
        let dst = self.alloc_reg(bytecode::Type::Bool);

        let mut lhs = self.emit_expr(chain.first);

        let mut exits = Vec::new();

        for (i, (op, operand)) in chain.rest.iter().enumerate() {
            if i > 0 {
                let exit = self.emit_jump(Instruction::JumpIfFalse {
                    cond: dst,
                    target: InstructionIndex::PENDING,
                });

                exits.push(exit);
            }

            let rhs = self.emit_expr(operand);

            match op {
                hir::op::IntComparison::Eq => self.instructions.push(Instruction::EqInt {
                    a: lhs,
                    b: rhs,
                    dst,
                }),
                hir::op::IntComparison::Ne => {
                    let tmp = self.alloc_reg(bytecode::Type::Bool);

                    self.instructions.extend([
                        Instruction::EqInt {
                            a: lhs,
                            b: rhs,
                            dst: tmp,
                        },
                        Instruction::NotBool { src: tmp, dst },
                    ]);

                    self.free_reg(tmp);
                }
                hir::op::IntComparison::Lt => self.instructions.push(Instruction::LtInt {
                    a: lhs,
                    b: rhs,
                    dst,
                }),
                hir::op::IntComparison::Gt => {
                    let tmp = self.alloc_reg(bytecode::Type::Bool);

                    self.instructions.extend([
                        Instruction::LeInt {
                            a: lhs,
                            b: rhs,
                            dst: tmp,
                        },
                        Instruction::NotBool { src: tmp, dst },
                    ]);

                    self.free_reg(tmp);
                }
                hir::op::IntComparison::Le => self.instructions.push(Instruction::LeInt {
                    a: lhs,
                    b: rhs,
                    dst,
                }),
                hir::op::IntComparison::Ge => {
                    let tmp = self.alloc_reg(bytecode::Type::Bool);

                    self.instructions.extend([
                        Instruction::LtInt {
                            a: lhs,
                            b: rhs,
                            dst: tmp,
                        },
                        Instruction::NotBool { src: tmp, dst },
                    ]);

                    self.free_reg(tmp);
                }
            }

            self.free_reg(lhs);

            lhs = rhs;
        }

        self.free_reg(lhs);

        for exit in exits {
            self.patch_jump(exit);
        }

        dst
    }

    fn emit_bool_comparison(&mut self, chain: &hir::Chain<hir::op::BoolComparison>) -> Reg {
        let dst = self.alloc_reg(bytecode::Type::Bool);

        let mut lhs = self.emit_expr(chain.first);

        let mut exits = Vec::new();

        for (i, (op, operand)) in chain.rest.iter().enumerate() {
            if i > 0 {
                let exit = self.emit_jump(Instruction::JumpIfFalse {
                    cond: dst,
                    target: InstructionIndex::PENDING,
                });

                exits.push(exit);
            }

            let rhs = self.emit_expr(operand);

            match op {
                hir::op::BoolComparison::Eq => self.instructions.push(Instruction::EqBool {
                    a: lhs,
                    b: rhs,
                    dst,
                }),
                hir::op::BoolComparison::Ne => {
                    let tmp = self.alloc_reg(bytecode::Type::Bool);

                    self.instructions.extend([
                        Instruction::EqBool {
                            a: lhs,
                            b: rhs,
                            dst: tmp,
                        },
                        Instruction::NotBool { src: tmp, dst },
                    ]);

                    self.free_reg(tmp);
                }
            }

            self.free_reg(lhs);

            lhs = rhs;
        }

        self.free_reg(lhs);

        for exit in exits {
            self.patch_jump(exit);
        }

        dst
    }

    fn emit_str_comparison(&mut self, chain: &hir::Chain<hir::op::StrComparison>) -> Reg {
        let dst = self.alloc_reg(bytecode::Type::Bool);

        let mut lhs = self.emit_expr(chain.first);

        let mut exits = Vec::new();

        for (i, (op, operand)) in chain.rest.iter().enumerate() {
            if i > 0 {
                let exit = self.emit_jump(Instruction::JumpIfFalse {
                    cond: dst,
                    target: InstructionIndex::PENDING,
                });

                exits.push(exit);
            }

            let rhs = self.emit_expr(operand);

            match op {
                hir::op::StrComparison::Eq => self.instructions.push(Instruction::EqStr {
                    a: lhs,
                    b: rhs,
                    dst,
                }),
                hir::op::StrComparison::Ne => {
                    let tmp = self.alloc_reg(bytecode::Type::Bool);

                    self.instructions.extend([
                        Instruction::EqStr {
                            a: lhs,
                            b: rhs,
                            dst: tmp,
                        },
                        Instruction::NotBool { src: tmp, dst },
                    ]);

                    self.free_reg(tmp);
                }
            }

            self.free_reg(lhs);

            lhs = rhs;
        }

        self.free_reg(lhs);

        for exit in exits {
            self.patch_jump(exit);
        }

        dst
    }

    fn emit_sum(&mut self, chain: &hir::Chain<hir::op::Sum>) -> Reg {
        let dst = self.alloc_reg(bytecode::Type::Int);

        chain
            .rest
            .iter()
            .fold(self.emit_expr(chain.first), |lhs, (op, operand)| {
                let rhs = self.emit_expr(operand);

                self.instructions.push(match op {
                    hir::op::Sum::Add => Instruction::AddInt {
                        a: lhs,
                        b: rhs,
                        dst,
                    },
                    hir::op::Sum::Sub => Instruction::SubInt {
                        a: lhs,
                        b: rhs,
                        dst,
                    },
                });

                if lhs != dst {
                    self.free_reg(lhs);
                }

                self.free_reg(rhs);

                dst
            });

        dst
    }

    fn emit_concat(&mut self, strings: &[hir::Expr]) -> Reg {
        let dst = self.alloc_reg(bytecode::Type::Str);

        strings
            .iter()
            .skip(1)
            .fold(self.emit_expr(&strings[0]), |lhs, operand| {
                let rhs = self.emit_expr(operand);

                self.instructions.push(Instruction::ConcatStr {
                    a: lhs,
                    b: rhs,
                    dst,
                });

                if lhs != dst {
                    self.free_reg(lhs);
                }

                self.free_reg(rhs);

                dst
            })
    }

    fn emit_product(&mut self, chain: &hir::Chain<hir::op::Product>) -> Reg {
        let dst = self.alloc_reg(bytecode::Type::Int);

        chain
            .rest
            .iter()
            .fold(self.emit_expr(chain.first), |lhs, (op, operand)| {
                let rhs = self.emit_expr(operand);

                self.instructions.push(match op {
                    hir::op::Product::Mul => Instruction::MulInt {
                        a: lhs,
                        b: rhs,
                        dst,
                    },
                    hir::op::Product::Div => Instruction::DivInt {
                        a: lhs,
                        b: rhs,
                        dst,
                    },
                    hir::op::Product::Mod => Instruction::ModInt {
                        a: lhs,
                        b: rhs,
                        dst,
                    },
                });

                if lhs != dst {
                    self.free_reg(lhs);
                }

                self.free_reg(rhs);

                dst
            });

        dst
    }

    fn emit_power(&mut self, operands: &[Spanned<hir::Expr>]) -> Reg {
        let dst = self.alloc_reg(bytecode::Type::Int);

        let operands: Box<_> = operands
            .iter()
            .map(|operand| self.emit_expr(operand))
            .collect();

        operands
            .iter()
            .rev()
            .skip(1)
            .fold(operands[operands.len() - 1], |rhs, &lhs| {
                self.instructions.push(Instruction::PowInt {
                    a: lhs,
                    b: rhs,
                    dst,
                });

                self.free_reg(rhs);
                self.free_reg(lhs);

                dst
            })
    }

    fn emit_call(&mut self, call: &hir::Call) -> Reg {
        call.calls.iter().fold(
            self.emit_expr(call.callee),
            |src, &(ty, hir::Args(args))| {
                let regs: Box<_> = args
                    .iter()
                    .map(|arg| self.alloc_reg(Self::emit_ty(arg.ty())))
                    .collect();

                for (arg, dst) in args.iter().zip(regs.iter().copied()) {
                    let src = self.emit_expr(arg);

                    self.instructions.push(Instruction::Copy { src, dst });
                    self.free_reg(src);
                }

                let dst = self.alloc_reg(Self::emit_ty(ty));

                self.instructions.push(Instruction::Call {
                    src,
                    args: args.len() as u32,
                    dst,
                });

                self.free_reg(src);

                for reg in regs {
                    self.free_reg(reg);
                }

                dst
            },
        )
    }

    fn emit_global(&mut self, id: GlobalId) -> Reg {
        let dst = self.alloc_reg(Self::emit_ty(self.hir.global(id).ty()));
        self.instructions.push(Instruction::GetGlobal { id, dst });

        dst
    }

    fn emit_function(&mut self, id: FunctionId) -> Reg {
        let dst = self.alloc_reg(Self::emit_ty(id.ty()));
        self.instructions.push(Instruction::LoadFunc { id, dst });

        dst
    }

    fn emit_string(&mut self, index: pool::Index) -> Reg {
        let dst = self.alloc_reg(bytecode::Type::Str);

        let id = self.alloc_const(Const::String(self.pool.resolve(index).into()));
        self.instructions.push(Instruction::LoadConst { id, dst });

        dst
    }

    fn emit_integer(&mut self, value: i64) -> Reg {
        let dst = self.alloc_reg(bytecode::Type::Int);

        if let Ok::<i16, _>(value) = value.try_into() {
            self.instructions.push(Instruction::LoadInt { value, dst });

            return dst;
        }

        let id = self.alloc_const(Const::Integer(value));
        self.instructions.push(Instruction::LoadConst { id, dst });

        dst
    }

    fn emit_bool(&mut self, value: bool) -> Reg {
        let dst = self.alloc_reg(bytecode::Type::Bool);
        self.instructions.push(Instruction::LoadBool { value, dst });

        dst
    }
}
