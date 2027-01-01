use std::process::ExitCode;

use bumpalo::Bump;
use rustyline::{DefaultEditor, error::ReadlineError};
use tau::{
    analyzer::Analyzer,
    diagnostics::DiagnosticEngine,
    emitter::Emitter,
    lexer::Lexer,
    native::Natives,
    natives,
    parser::Parser,
    source,
    vm::{Heap, Vm, VmLimit},
};
use tau_macros::native;

use crate::DIAGNOSTICS_RENDERER;

#[native]
fn print(string: &str) {
    println!("{string}");
}

const NATIVES: Natives<Heap> = natives![Heap: print];

pub fn run() -> ExitCode {
    let Ok(mut editor) = DefaultEditor::new() else {
        return ExitCode::FAILURE;
    };

    let mut buffer = String::new();

    loop {
        let line = match editor.readline(">>> ") {
            Ok(line) => line,
            Err(ReadlineError::Interrupted) => continue,
            Err(ReadlineError::Eof) => break,
            Err(_) => return ExitCode::FAILURE,
        };

        if line.trim_end() == ":quit" {
            break;
        }

        let mut map = source::Map::new();
        let id = map.add("<repl>", buffer.clone() + &line + "\n");

        let arena = Bump::new();
        let diagnostics = DiagnosticEngine::new(&arena);

        let lexer = Lexer::with_natives(map.get(id), &arena, NATIVES, &diagnostics);
        let parser = Parser::new(lexer, &arena, &diagnostics);
        let ast = parser.parse();

        if diagnostics.is_err() {
            for render in diagnostics.render(&map, &ast.pool, &DIAGNOSTICS_RENDERER) {
                anstream::eprintln!("{render}\n");
            }

            continue;
        }

        let analyzer = Analyzer::with_natives(&arena, &diagnostics, &ast, NATIVES);
        let hir = analyzer.analyze();

        for render in diagnostics.render(&map, &ast.pool, &DIAGNOSTICS_RENDERER) {
            anstream::eprintln!("{render}\n");
        }

        if diagnostics.is_err() {
            continue;
        }

        let emitter = Emitter::new(&hir, &ast.pool);
        let program = emitter.emit();

        // TODO: use a single persistent vm
        // will need a way for the emitter to append to the bytecode
        // also needs recoverable panics, so probably an exception system
        let mut vm = Vm::new(&program, NATIVES);

        if let Err(panic) = vm.run(VmLimit::new(0x0FFF_FFFF)) {
            anstream::eprintln!("VM panicked: {panic:?}");

            continue;
        }

        buffer.push_str(&line);
        buffer.push('\n');
    }

    ExitCode::SUCCESS
}
