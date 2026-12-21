use alloc::vec::Vec;

use bumpalo::{Bump, collections::Vec as BumpVec};

use crate::{
    analyzer::diagnostics::{
        CannotCompareType, CannotShadowInSameScope, CannotUseRelationalOperatorsHere,
        DuplicateFunctionName, GlobalVarMustBeInitialized, InvalidAssignment, NonCallableType,
        StringsCannotBeSubtracted, UndeclaredVariable, UnexpectedType, UnknownType,
        ValueIsNotAssignable, WrongNumberOfArgs,
    },
    ast::{self, Ast},
    diagnostics::{DiagnosticEngine, UnspannedDiagnostic},
    hir::{self, FunctionId, GlobalId, LocalId, Ty as _, op},
    lexer::pool::{self, builtin},
    source::{self, HasSpan as _, Spanned},
};

mod diagnostics;

#[derive(Clone, Copy)]
enum Binding {
    Local(LocalId),
    Global(GlobalId),
    Function(FunctionId),
}

pub struct Analyzer<'arena, 'ast, 'd, 'diag> {
    arena: &'arena Bump,
    diags: &'d DiagnosticEngine<'diag>,

    ast: &'ast Ast<'ast>,

    sigs: Vec<(pool::Index, hir::FnSig<'arena>)>,
    globals: BumpVec<'arena, hir::Global>,
    visible_globals: u32,

    body: Body,
}

type Result<'diag, T> = core::result::Result<T, &'diag mut dyn UnspannedDiagnostic>;

struct Body {
    locals: Vec<hir::Local>,
    scope: Vec<LocalId>,
    scope_starts: Vec<u32>,
    is_entrypoint: bool,
    ret: hir::Type,
}

impl Body {
    const fn new(ret: hir::Type) -> Self {
        Self {
            locals: Vec::new(),
            scope: Vec::new(),
            scope_starts: Vec::new(),
            is_entrypoint: false,
            ret,
        }
    }

    const fn new_entrypoint() -> Self {
        Self {
            locals: Vec::new(),
            scope: Vec::new(),
            scope_starts: Vec::new(),
            is_entrypoint: true,
            ret: hir::Type::Unit,
        }
    }

    fn enter_scope(&mut self) {
        self.scope_starts.push(self.scope.len() as u32);
    }

    fn exit_scope(&mut self) {
        let Some(start) = self.scope_starts.pop() else {
            return;
        };

        self.scope.truncate(start as usize);
    }

    fn declare_local<'diag>(
        &mut self,
        diagnostics: &DiagnosticEngine<'diag>,
        name: pool::Index,
        ty: hir::Type,
    ) -> Result<'diag, LocalId> {
        let scope_start = self.scope_starts.last().copied().unwrap_or(0);

        if self.scope[scope_start as usize..]
            .iter()
            .any(|id| self.locals[id.index()].name == name)
        {
            return Err(diagnostics.create(CannotShadowInSameScope::new(name)));
        }

        let id = LocalId::new(self.locals.len() as u32);

        self.locals.push(hir::Local { name, ty });
        self.scope.push(id);

        Ok(id)
    }

    fn lookup_local(&self, name: pool::Index) -> Option<LocalId> {
        self.scope
            .iter()
            .rev()
            .copied()
            .find(|id| self.locals[id.index()].name == name)
    }
}

impl<'arena, 'ast, 'd, 'diag> Analyzer<'arena, 'ast, 'd, 'diag> {
    pub fn new(
        arena: &'arena Bump,
        diags: &'d DiagnosticEngine<'diag>,
        ast: &'ast Ast<'ast>,
    ) -> Self {
        Self {
            arena,
            diags,

            ast,

            sigs: Vec::new(),
            globals: BumpVec::new_in(arena),
            visible_globals: 0,

            body: Body::new(hir::Type::Unit),
        }
    }

    fn collect_sigs(&mut self) {
        for function in self.ast.nodes.iter().filter_map(|item| match item {
            Spanned(ast::Item::FunctionDecl(decl), _) => Some(decl),
            _ => None,
        }) {
            if self.diags.is_fatal() {
                break;
            }

            for &(name, _) in &self.sigs {
                if name != function.ident.index() {
                    continue;
                }

                let _ = self
                    .diags
                    .create_and_emit(DuplicateFunctionName::new_spanned(
                        name,
                        function.ident.span(),
                    ));
            }

            self.sigs.push((
                function.ident.index(),
                hir::FnSig {
                    params: self.arena.alloc_slice_fill_iter(
                        function.params.iter().map(|&(_, ty)| self.resolve_ty(ty)),
                    ),
                    ret: function
                        .ret
                        .map_or(hir::Type::Unit, |ty| self.resolve_ty(ty)),
                },
            ));
        }
    }

    fn collect_globals(&mut self) {
        for var in self.ast.nodes.iter().filter_map(|item| match item {
            Spanned(ast::Item::Stmt(Spanned(ast::Stmt::VarDecl(decl), _)), _) => Some(decl),
            _ => None,
        }) {
            if self.diags.is_fatal() {
                break;
            }

            if var.definition.is_none() {
                let _ = self
                    .diags
                    .create_and_emit(GlobalVarMustBeInitialized::new_spanned(
                        var.ident.index(),
                        var.ident.span(),
                    ));
            }

            for global in &self.globals {
                if global.name != var.ident.index() {
                    continue;
                }

                let _ = self
                    .diags
                    .create_and_emit(CannotShadowInSameScope::new_spanned(
                        global.name,
                        var.ident.span(),
                    ));
            }

            for &(name, _) in &self.sigs {
                if name != var.ident.index() {
                    continue;
                }

                let _ = self
                    .diags
                    .create_and_emit(CannotShadowInSameScope::new_spanned(name, var.ident.span()));
            }

            self.globals.push(hir::Global {
                name: var.ident.index(),
                ty: self.resolve_ty(var.ty),
            });
        }
    }

    fn collect_bodies(&mut self) -> BumpVec<'arena, hir::Function<'arena>> {
        let decls: Vec<_> = self
            .ast
            .nodes
            .iter()
            .filter_map(|item| match item {
                Spanned(ast::Item::FunctionDecl(decl), _) => Some(decl),
                _ => None,
            })
            .collect();

        let mut functions = BumpVec::with_capacity_in(self.sigs.len() + 1, self.arena);

        for (index, decl) in decls.iter().copied().enumerate().take(self.sigs.len()) {
            if self.diags.is_fatal() {
                break;
            }

            let (_, signature) = self.sigs[index];

            self.body = Body::new(signature.ret);
            self.body.enter_scope();

            for i in 0..signature.params.len() {
                let ident = decl.params[i].0;
                let ty = signature.params[i];

                if let Err(diagnostic) = self.body.declare_local(self.diags, ident.index(), ty) {
                    diagnostic.attach_span(ident.span());
                    let _ = self.diags.emit(diagnostic);

                    break;
                }
            }

            let body = self.analyze_block(decl.body);

            if !body.ty().compatible(signature.ret) {
                let _ = self.diags.create_and_emit(UnexpectedType::new_spanned(
                    signature.ret,
                    body.ty(),
                    decl.body.span(),
                ));
            }

            let locals = self
                .arena
                .alloc_slice_fill_iter(self.body.locals.iter().copied());

            self.body.exit_scope();

            functions.push(hir::Function {
                name: decl.ident.index(),
                signature,
                locals,
                body,
            });
        }

        functions
    }

    fn create_entrypoint(&mut self) -> hir::Function<'arena> {
        self.body = Body::new_entrypoint();

        let mut stmts = BumpVec::new_in(self.arena);

        stmts.extend(self.ast.nodes.iter().filter_map(|item| match item {
            Spanned(ast::Item::Stmt(Spanned(ast::Stmt::VarDecl(decl), _)), _) => {
                decl.definition.map(|value| {
                    if self.diags.is_fatal() {
                        return hir::Stmt::Assign(hir::Assign {
                            target: hir::Location::Error.spanned(source::Span::default()),
                            value: self.arena.alloc(
                                hir::Expr::Error
                                    .spanned(source::Span::default())
                                    .typed(hir::Type::Error),
                            ),
                        })
                        .spanned(decl.span());
                    }

                    let (location, ty) = self
                        .globals
                        .iter()
                        .enumerate()
                        .find_map(|(id, global)| {
                            (global.name == decl.ident.index()).then_some((
                                hir::Location::Global(GlobalId::new(id as u32)),
                                global.ty(),
                            ))
                        })
                        .unwrap_or((hir::Location::Error, hir::Type::Error));

                    let value = self.arena.alloc(self.analyze_expr(value));
                    self.expect_ty(ty, value);

                    self.visible_globals += 1;

                    hir::Stmt::Assign(hir::Assign {
                        target: location.spanned(decl.ident.span()),
                        value,
                    })
                    .spanned(decl.span())
                })
            }
            Spanned(ast::Item::Stmt(stmt), _) => self.analyze_stmt(stmt),
            _ => None,
        }));

        hir::Function {
            name: builtin::ENTRYPOINT_FUNC,
            signature: hir::FnSig {
                params: &[],
                ret: hir::Type::Unit,
            },
            locals: &[],
            body: hir::Block {
                stmts: stmts.into_bump_slice(),
                ret: None,
            },
        }
    }

    #[must_use]
    pub fn analyze(mut self) -> hir::Program<'arena> {
        self.collect_sigs();
        self.collect_globals();
        let mut functions = self.collect_bodies();
        functions.push(self.create_entrypoint());

        let functions = functions.into_bump_slice();

        hir::Program {
            globals: self.globals.into_bump_slice(),
            functions,
            entry: FunctionId::new(functions.len() as u32 - 1),
        }
    }

    fn resolve_binding(&self, name: pool::Index) -> Option<Binding> {
        if let Some(id) = self.body.lookup_local(name) {
            return Some(Binding::Local(id));
        }

        if let Some(id) = self
            .globals
            .iter()
            .enumerate()
            .take(if self.body.is_entrypoint {
                self.visible_globals as usize
            } else {
                usize::MAX
            })
            .find_map(|(id, global)| (global.name == name).then_some(GlobalId::new(id as u32)))
        {
            return Some(Binding::Global(id));
        }

        if let Some(id) =
            self.sigs.iter().enumerate().find_map(|(id, signature)| {
                (signature.0 == name).then_some(FunctionId::new(id as u32))
            })
        {
            return Some(Binding::Function(id));
        }

        None
    }

    fn resolve_ty(&self, ty: Spanned<ast::Type>) -> hir::Type {
        match ty.index() {
            builtin::INT => hir::Type::Int,
            builtin::BOOL => hir::Type::Bool,
            builtin::STR => hir::Type::Str,
            _ => {
                let _ = self
                    .diags
                    .create_and_emit(UnknownType::new_spanned(ty.index(), ty.span()));

                hir::Type::Error
            }
        }
    }

    fn expect_ty<T>(&self, expected: hir::Type, node: &hir::Typed<T>) {
        if node.ty().compatible(expected) {
            return;
        }

        let _ = self.diags.create_and_emit(UnexpectedType::new_spanned(
            expected,
            node.ty(),
            node.span(),
        ));
    }

    fn analyze_stmt(
        &mut self,
        stmt: &Spanned<ast::Stmt<'ast>>,
    ) -> Option<Spanned<hir::Stmt<'arena>>> {
        let span = stmt.span();

        match stmt.as_ref() {
            ast::Stmt::Empty => None,
            ast::Stmt::VarDecl(var) => Some(hir::Stmt::Var(self.analyze_var_decl(var))),
            ast::Stmt::Assignment(assignment) => {
                Some(hir::Stmt::Assign(self.analyze_assignment(assignment)))
            }
            ast::Stmt::Expr(expr) => {
                Some(hir::Stmt::Expr(self.arena.alloc(self.analyze_expr(expr))))
            }
        }
        .map(|stmt| stmt.spanned(span))
    }

    fn analyze_var_decl(&mut self, var: &ast::VarDecl<'ast>) -> hir::VarDecl<'arena> {
        let ty = self.resolve_ty(var.ty);

        let init = var.definition.map(|expr| {
            let expr = self.analyze_expr(expr);
            self.expect_ty(ty, &expr);

            &*self.arena.alloc(expr)
        });

        let id = match self.body.declare_local(self.diags, var.ident.index(), ty) {
            Ok(id) => id,
            Err(diagnostic) => {
                diagnostic.attach_span(var.ident.span());
                let _ = self.diags.emit(diagnostic);

                LocalId::new(self.body.locals.len().saturating_sub(1) as u32)
            }
        };

        hir::VarDecl { id, init }
    }

    fn analyze_assignment(&mut self, assignment: &ast::Assignment<'ast>) -> hir::Assign<'arena> {
        let (location, ty) = if let ast::Expr::Ident(ident) = assignment.target.as_ref() {
            match self.resolve_binding(ident.index()) {
                Some(Binding::Local(id)) => {
                    (hir::Location::Local(id), self.body.locals[id.index()].ty())
                }
                Some(Binding::Global(id)) => {
                    (hir::Location::Global(id), self.globals[id.index()].ty())
                }
                Some(Binding::Function(id)) => {
                    let _ = self
                        .diags
                        .create_and_emit(ValueIsNotAssignable::new_spanned(
                            hir::Type::Fn(id),
                            assignment.target.span(),
                        ));

                    (hir::Location::Error, hir::Type::Error)
                }
                None => {
                    let _ = self.diags.create_and_emit(UndeclaredVariable::new_spanned(
                        ident.index(),
                        assignment.target.span(),
                    ));

                    (hir::Location::Error, hir::Type::Error)
                }
            }
        } else {
            let _ = self.diags.create_and_emit(InvalidAssignment::new_spanned(
                assignment.target.span().to(assignment.value.span()),
            ));

            (hir::Location::Error, hir::Type::Error)
        };

        let value = self.arena.alloc(self.analyze_expr(assignment.value));
        self.expect_ty(ty, value);

        hir::Assign {
            target: location.spanned(assignment.target.span()),
            value,
        }
    }

    fn analyze_expr(&mut self, expr: &Spanned<ast::Expr<'ast>>) -> hir::Typed<hir::Expr<'arena>> {
        match expr {
            Spanned(ast::Expr::If(node), span) => {
                let node = self.analyze_if(node);
                let ty = node.ty();

                hir::Expr::If(node).spanned(*span).typed(ty)
            }
            Spanned(ast::Expr::While(node), span) => {
                let node = self.arena.alloc(self.analyze_while(node));

                hir::Expr::While(node).spanned(*span).typed(node.ty())
            }
            Spanned(ast::Expr::Block(block), span) => {
                let block = self.analyze_block(block);
                let ty = block.ty();

                hir::Expr::Block(block).spanned(*span).typed(ty)
            }
            &Spanned(ast::Expr::Logical(op, operands), span) => self
                .analyze_logical(op, operands)
                .spanned(span)
                .typed(hir::Type::Bool),
            &Spanned(ast::Expr::Not(expr), span) => {
                self.analyze_not(expr).spanned(span).typed(hir::Type::Bool)
            }
            Spanned(ast::Expr::Comparison(chain), span) => {
                hir::Expr::Comparison(self.analyze_comparison(chain))
                    .spanned(*span)
                    .typed(hir::Type::Bool)
            }
            Spanned(ast::Expr::Sum(chain), span) => {
                let (sum, ty) = self.analyze_sum(chain);

                sum.spanned(*span).typed(ty)
            }
            Spanned(ast::Expr::Product(chain), span) => {
                hir::Expr::Product(self.analyze_product(chain))
                    .spanned(*span)
                    .typed(hir::Type::Int)
            }
            &Spanned(ast::Expr::Negation(expr), span) => self
                .analyze_negation(expr)
                .spanned(span)
                .typed(hir::Type::Int),
            &Spanned(ast::Expr::Power(operands), span) => self
                .analyze_power(operands)
                .spanned(span)
                .typed(hir::Type::Int),
            Spanned(ast::Expr::Call(call), span) => {
                let (call, ty) = self.analyze_call(call);

                hir::Expr::Call(call).spanned(*span).typed(ty)
            }
            &Spanned(ast::Expr::Ident(ident), span) => {
                let (expr, ty) = self.analyze_ident(ident.spanned(span));

                expr.spanned(span).typed(ty)
            }
            &Spanned(ast::Expr::String(index), span) => Self::analyze_string(index)
                .spanned(span)
                .typed(hir::Type::Str),
            &Spanned(ast::Expr::Integer(value), span) => Self::analyze_integer(value)
                .spanned(span)
                .typed(hir::Type::Int),
            &Spanned(ast::Expr::Bool(value), span) => Self::analyze_bool(value)
                .spanned(span)
                .typed(hir::Type::Bool),
        }
    }

    fn analyze_if(&mut self, node: &ast::If<'ast>) -> hir::If<'arena> {
        let mut ty = hir::Type::Error;

        let branches = self
            .arena
            .alloc_slice_fill_iter(node.branches.iter().enumerate().map(|(i, branch)| {
                let cond = self.analyze_expr(&branch.cond);
                self.expect_ty(hir::Type::Bool, &cond);

                let body = self.analyze_block(&branch.body);

                if i == 0 {
                    ty = body.ty();
                }

                if !body.ty().compatible(ty) {
                    let _ = self.diags.create_and_emit(UnexpectedType::new_spanned(
                        ty,
                        body.ty(),
                        branch.body.span(),
                    ));
                }

                hir::Branch {
                    cond: cond.into_spanned(),
                    body,
                }
            }));

        let else_block = node.else_block.map(|block| {
            let typed = &*self.arena.alloc(self.analyze_block(block));

            if !typed.ty().compatible(ty) {
                let _ = self.diags.create_and_emit(UnexpectedType::new_spanned(
                    ty,
                    typed.ty(),
                    block.span(),
                ));
            }

            typed
        });

        hir::If {
            branches,
            else_block,
        }
    }

    fn analyze_while(&mut self, node: &ast::While<'ast>) -> hir::While<'arena> {
        let cond = self.analyze_expr(node.cond);
        self.expect_ty(hir::Type::Bool, &cond);

        let body = self.analyze_block(node.body);

        hir::While {
            cond: cond.into_spanned(),
            body,
        }
    }

    fn analyze_block(&mut self, block: &ast::Block<'ast>) -> hir::Block<'arena> {
        self.body.enter_scope();

        let mut stmts = BumpVec::new_in(self.arena);
        stmts.extend(
            block
                .stmts
                .iter()
                .filter_map(|stmt| self.analyze_stmt(stmt)),
        );
        let stmts = stmts.into_bump_slice();

        let ret = block.ret.as_ref().map(|ast::Return(expr)| hir::Return {
            value: expr.map(|expr| {
                let expr = &*self.arena.alloc(self.analyze_expr(expr));
                self.expect_ty(self.body.ret, expr);

                expr
            }),
        });

        self.body.exit_scope();

        hir::Block { stmts, ret }
    }

    fn analyze_logical(
        &mut self,
        op: ast::op::Logical,
        operands: &[Spanned<ast::Expr<'ast>>],
    ) -> hir::Expr<'arena> {
        let operands = self
            .arena
            .alloc_slice_fill_iter(operands.iter().map(|expr| {
                let operand = self.analyze_expr(expr);
                self.expect_ty(hir::Type::Bool, &operand);

                operand.into_spanned()
            }));

        hir::Expr::Logical(op, operands)
    }

    fn analyze_not(&mut self, expr: &Spanned<ast::Expr<'ast>>) -> hir::Expr<'arena> {
        let expr = self.arena.alloc(self.analyze_expr(expr));
        self.expect_ty(hir::Type::Bool, expr);

        hir::Expr::Unary(op::Unary::Not, expr)
    }

    fn analyze_comparison(
        &mut self,
        comparison: &ast::Chain<'ast, ast::op::Comparison>,
    ) -> hir::Chain<'arena, hir::op::Comparison> {
        let first = self.analyze_expr(comparison.first);

        let allow_relational_ops = match first.ty() {
            hir::Type::Int | hir::Type::Error => true,
            hir::Type::Fn(id) => {
                let _ = self.diags.create_and_emit(CannotCompareType::new_spanned(
                    hir::Type::Fn(id),
                    first.span(),
                ));

                false
            }
            _ => false,
        };

        let rest =
            self.arena
                .alloc_slice_fill_iter(comparison.rest.iter().map(|(op, expr)| {
                    if !allow_relational_ops && {
                        use ast::op::Comparison as Cmp;

                        matches!(op, Cmp::Lt | Cmp::Gt | Cmp::Le | Cmp::Ge)
                    } {
                        let _ = self.diags.create_and_emit(
                            CannotUseRelationalOperatorsHere::new_spanned(expr.span()),
                        );
                    }

                    let expr = self.analyze_expr(expr);
                    self.expect_ty(first.ty(), &expr);

                    (*op, expr.into_spanned())
                }));

        hir::Chain {
            first: self.arena.alloc(first.into_spanned()),
            rest,
        }
    }

    fn analyze_sum(
        &mut self,
        sum: &ast::Chain<'ast, ast::op::Sum>,
    ) -> (hir::Expr<'arena>, hir::Type) {
        let first = self.analyze_expr(sum.first);

        match first.ty() {
            hir::Type::Int => {
                let rest = self
                    .arena
                    .alloc_slice_fill_iter(sum.rest.iter().map(|(op, expr)| {
                        let expr = self.analyze_expr(expr);
                        self.expect_ty(hir::Type::Int, &expr);

                        (*op, expr.into_spanned())
                    }));

                (
                    hir::Expr::Sum(hir::Chain {
                        first: self.arena.alloc(first.into_spanned()),
                        rest,
                    }),
                    hir::Type::Int,
                )
            }
            hir::Type::Str => {
                let mut strings = BumpVec::with_capacity_in(sum.rest.len() + 1, self.arena);
                strings.push(first.into_inner());
                strings.extend(sum.rest.iter().map(|(op, expr)| {
                    if *op == ast::op::Sum::Sub {
                        let _ = self
                            .diags
                            .create_and_emit(StringsCannotBeSubtracted::new_spanned(expr.span()));
                    }

                    let expr = self.analyze_expr(expr);
                    self.expect_ty(hir::Type::Str, &expr);

                    expr.into_inner()
                }));

                let strings = strings.into_bump_slice();

                (hir::Expr::Concat(strings), hir::Type::Str)
            }
            _ => {
                self.expect_ty(hir::Type::Int, &first);

                (hir::Expr::Error, hir::Type::Error)
            }
        }
    }

    fn analyze_product(
        &mut self,
        product: &ast::Chain<'ast, ast::op::Product>,
    ) -> hir::Chain<'arena, hir::op::Product> {
        let first = self.analyze_expr(product.first);
        self.expect_ty(hir::Type::Int, &first);

        let rest = self
            .arena
            .alloc_slice_fill_iter(product.rest.iter().map(|(op, expr)| {
                let expr = self.analyze_expr(expr);
                self.expect_ty(hir::Type::Int, &expr);

                (*op, expr.into_spanned())
            }));

        hir::Chain {
            first: self.arena.alloc(first.into_spanned()),
            rest,
        }
    }

    fn analyze_negation(&mut self, expr: &Spanned<ast::Expr<'ast>>) -> hir::Expr<'arena> {
        let expr = self.analyze_expr(expr);
        self.expect_ty(hir::Type::Int, &expr);

        hir::Expr::Unary(op::Unary::Neg, self.arena.alloc(expr.into_inner()))
    }

    fn analyze_power(&mut self, operands: &[Spanned<ast::Expr<'ast>>]) -> hir::Expr<'arena> {
        let operands = self
            .arena
            .alloc_slice_fill_iter(operands.iter().map(|expr| {
                let expr = self.analyze_expr(expr);
                self.expect_ty(hir::Type::Int, &expr);

                expr.into_spanned()
            }));

        hir::Expr::Power(operands)
    }

    fn analyze_call(&mut self, call: &ast::Call<'ast>) -> (hir::Call<'arena>, hir::Type) {
        let callee = self.analyze_expr(call.callee);

        let mut ty = callee.ty();

        let calls = self
            .arena
            .alloc_slice_try_fill_iter(call.calls.iter().map(|ast::Args(args)| {
                let id = match ty {
                    hir::Type::Fn(id) => id,
                    hir::Type::Error => return Err(()),
                    _ => {
                        let _ = self
                            .diags
                            .create_and_emit(NonCallableType::new_spanned(ty, callee.span()));

                        ty = hir::Type::Error;

                        return Err(());
                    }
                };

                let (_, signature) = &self.sigs[id.index()];
                ty = signature.ret;

                if args.len() != signature.params.len() {
                    let _ = self.diags.create_and_emit(WrongNumberOfArgs::new_spanned(
                        signature.params.len(),
                        args.len(),
                        callee.span(),
                    ));
                }

                Ok(hir::Args(self.arena.alloc_slice_fill_iter(
                    args.iter().zip(signature.params).map(|(expr, &ty)| {
                        let expr = self.analyze_expr(expr);
                        self.expect_ty(ty, &expr);

                        expr.into_spanned()
                    }),
                )))
            }))
            .unwrap_or_default();

        (
            hir::Call {
                callee: self.arena.alloc(callee.into_inner()),
                calls,
            },
            ty,
        )
    }

    fn analyze_ident(&self, ident: Spanned<ast::Ident>) -> (hir::Expr<'arena>, hir::Type) {
        match self.resolve_binding(ident.index()) {
            Some(Binding::Local(id)) => (hir::Expr::Local(id), self.body.locals[id.index()].ty()),
            Some(Binding::Global(id)) => (hir::Expr::Global(id), self.globals[id.index()].ty()),
            Some(Binding::Function(id)) => (hir::Expr::Function(id), hir::Type::Fn(id)),
            None => {
                let _ = self
                    .diags
                    .create_and_emit(UndeclaredVariable::new_spanned(ident.index(), ident.span()));

                (hir::Expr::Error, hir::Type::Error)
            }
        }
    }

    const fn analyze_string(index: pool::Index) -> hir::Expr<'arena> {
        hir::Expr::String(index)
    }

    const fn analyze_integer(integer: i64) -> hir::Expr<'arena> {
        hir::Expr::Integer(integer)
    }

    const fn analyze_bool(boolean: bool) -> hir::Expr<'arena> {
        hir::Expr::Bool(boolean)
    }
}
