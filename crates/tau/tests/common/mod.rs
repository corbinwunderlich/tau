use bumpalo::Bump;
use tau::{
    analyzer::Analyzer,
    ast::Ast,
    bytecode,
    diagnostics::DiagnosticEngine,
    emitter::Emitter,
    hir,
    lexer::{
        Lex, Lexer,
        pool::{self, Pool},
        token::Token,
    },
    mem::Allocator,
    native::{Native, Natives},
    parser::Parser,
    source::{self, Spanned},
    vm::{Heap, Panic, Vm, VmLimit},
};

fn new_entry_and_diagnostics<'src>(
    text: impl Into<&'src str>,
) -> (
    &'static Bump,
    &'src source::Map<'src>,
    &'src source::Entry<'src>,
    &'static mut DiagnosticEngine<'static>,
) {
    let map = Box::leak(Box::new(source::Map::new()));
    let id = map.add("", text.into());
    let entry = map.get(id);

    let diagnostics = Box::leak(Box::new(DiagnosticEngine::new(Box::leak(Box::new(
        Bump::new(),
    )))));

    (Box::leak(Box::new(Bump::new())), map, entry, diagnostics)
}

pub fn lex<'src>(
    text: impl Into<&'src str>,
) -> (
    &'src source::Map<'src>,
    Pool<pool::Resolved<'static>>,
    &'static mut DiagnosticEngine<'static>,
    Vec<Spanned<Token>>,
) {
    let (arena, map, entry, diagnostics) = new_entry_and_diagnostics(text);

    let mut lexer = Lexer::without_natives(entry, arena, diagnostics);
    let tokens = {
        let mut tokens = Vec::new();

        loop {
            let token = lexer.next_token();

            if *token == Token::Eof
                && tokens
                    .last()
                    .is_some_and(|token: &Spanned<Token>| **token == Token::Eof)
            {
                break;
            }

            tokens.push(token);
        }

        tokens
    };
    let pool = lexer.pool();

    (map, pool, diagnostics, tokens)
}

pub fn parse<'src>(
    text: impl Into<&'src str>,
) -> (
    &'static Bump,
    Ast<'static>,
    &'src source::Map<'src>,
    &'static mut DiagnosticEngine<'static>,
) {
    let (arena, map, entry, diagnostics) = new_entry_and_diagnostics(text);

    let lexer = Lexer::without_natives(entry, arena, diagnostics);
    let parser = Parser::new(lexer, arena, diagnostics);
    let ast = parser.parse();

    (arena, ast, map, diagnostics)
}

pub fn analyze<'src>(
    text: impl Into<&'src str>,
) -> (
    &'static Bump,
    hir::Program<'static>,
    Pool<pool::Resolved<'static>>,
    &'src source::Map<'src>,
    &'static mut DiagnosticEngine<'static>,
) {
    let (arena, map, entry, diagnostics) = new_entry_and_diagnostics(text);

    let lexer = Lexer::without_natives(entry, arena, diagnostics);
    let parser = Parser::new(lexer, arena, diagnostics);
    let ast = parser.parse();
    let analyzer = Analyzer::without_natives(arena, diagnostics, &ast);
    let program = analyzer.analyze();

    (arena, program, ast.pool, map, diagnostics)
}

pub fn emit<'src>(
    text: impl Into<&'src str>,
) -> (bytecode::Program, Pool<pool::Resolved<'static>>) {
    let (arena, map, entry, diagnostics) = new_entry_and_diagnostics(text);

    let lexer = Lexer::without_natives(entry, arena, diagnostics);
    let parser = Parser::new(lexer, arena, diagnostics);
    let ast = parser.parse();
    let analyzer = Analyzer::without_natives(arena, diagnostics, &ast);
    let hir = analyzer.analyze();

    assert!(
        !diagnostics.is_err(),
        "{}",
        diagnostics
            .render(
                map,
                &ast.pool,
                &tau::diagnostics::renderer::AnnotateSnippetsRenderer::new(
                    &annotate_snippets::Renderer::plain()
                        .decor_style(annotate_snippets::renderer::DecorStyle::Ascii),
                ),
            )
            .join("\n")
    );

    let emitter = Emitter::new(&hir, &ast.pool);
    let program = emitter.emit();

    (program, ast.pool)
}

pub fn run<'src>(text: impl Into<&'src str>, natives: Natives<Heap>) -> Option<Panic> {
    let (arena, map, entry, diagnostics) = new_entry_and_diagnostics(text);

    let lexer = Lexer::with_natives(entry, arena, &natives, diagnostics);
    let parser = Parser::new(lexer, arena, diagnostics);
    let ast = parser.parse();
    let analyzer = Analyzer::with_natives(arena, diagnostics, &ast, &natives);
    let hir = analyzer.analyze();

    assert!(
        !diagnostics.is_err(),
        "{}",
        diagnostics
            .render(
                map,
                &ast.pool,
                &tau::diagnostics::renderer::AnnotateSnippetsRenderer::new(
                    &annotate_snippets::Renderer::plain()
                        .decor_style(annotate_snippets::renderer::DecorStyle::Ascii),
                ),
            )
            .join("\n")
    );

    let emitter = Emitter::new(&hir, &ast.pool);
    let program = emitter.emit();

    let mut vm = Vm::new(&program, natives);
    vm.run(VmLimit::new(0x0010_0000)).err()
}
