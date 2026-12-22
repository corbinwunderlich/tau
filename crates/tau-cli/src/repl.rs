use std::process::ExitCode;

use bumpalo::Bump;
use rustyline::{DefaultEditor, error::ReadlineError};
use tau::{
    analyzer::Analyzer, diagnostics::DiagnosticEngine, lexer::Lexer, parser::Parser, source,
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

        let lexer = Lexer::new(map.get(id), &arena, &diagnostics);
        let parser = Parser::new(lexer, &arena, &diagnostics);

        let ast = parser.parse();

        if !diagnostics.is_err() {
            let analyzer = Analyzer::new(&arena, &diagnostics, &ast);
            let _ = analyzer.analyze();
        }

        for render in diagnostics.render(&map, &ast.pool, &DIAGNOSTICS_RENDERER) {
            anstream::eprintln!("{render}\n");
        }

        if !diagnostics.is_err() {
            buffer.push_str(&line);
            buffer.push('\n');
        }
    }

    ExitCode::SUCCESS
}
