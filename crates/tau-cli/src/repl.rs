use std::process::ExitCode;

use bumpalo::Bump;
use rustyline::{DefaultEditor, error::ReadlineError};
use tau::{
    analyzer::Analyzer,
    diagnostics::DiagnosticEngine,
    emitter::Emitter,
    hir::{FunctionSignature, Native, Type},
    lexer::Lexer,
    parser::Parser,
    source,
    vm::{NativeFn, Value, Vm},
};

use crate::DIAGNOSTICS_RENDERER;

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

        let mut lexer = Lexer::new(map.get(id), &["print"], &arena, &diagnostics);
        let print_index = lexer.index_of("print");

        let parser = Parser::new(lexer, &arena, &diagnostics);
        let ast = parser.parse();

        let analyzer = Analyzer::new(
            &arena,
            &diagnostics,
            &ast,
            [Native {
                name: print_index,
                signature: FunctionSignature {
                    params: &[Type::Str],
                    ret: Type::Unit,
                },
            }],
        );
        let hir = analyzer.analyze();

        for render in diagnostics.render(&map, &ast.pool, &DIAGNOSTICS_RENDERER) {
            anstream::eprintln!("{render}\n");
        }

        if diagnostics.is_err() {
            continue;
        }

        let emitter = Emitter::new(&hir, &ast.pool);
        let program = emitter.emit();

        let natives: Box<[NativeFn]> = Box::new([(|heap, args| {
            println!("{}", unsafe { heap.get_str(args[0].byte as usize) });

            Value { byte: 0 }
        }) as NativeFn]);

        let mut vm = Vm::new(&program, natives);

        if let Err(panic) = vm.run() {
            anstream::eprintln!("VM panicked: {panic:?}");

            continue;
        }

        buffer.push_str(&line);
        buffer.push('\n');
    }

    ExitCode::SUCCESS
}
