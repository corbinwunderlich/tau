use std::{fs, process::ExitCode};

use annotate_snippets::{Renderer, renderer::DecorStyle};
use anyhow::{Context as _, Result};
use bumpalo::Bump;
use tau::{
    analyzer::Analyzer,
    ast::Ast,
    diagnostics::{DiagnosticEngine, renderer::AnnotateSnippetsRenderer},
    lexer::Lexer,
    parser::Parser,
    source,
};

mod cli;

fn main() -> Result<ExitCode> {
    let args = cli::parse_args();

    match args.command {
        cli::Command::Check { paths } => {
            let mut map = source::Map::new();

            let ids: Box<[_]> = paths
                .iter()
                .map(|path| {
                    let text = Box::leak(fs::read_to_string(path)?.into_boxed_str());

                    Ok(map.add(
                        path.to_str()
                            .context("non utf-8 file names are not allowed")?,
                        &*text,
                    ))
                })
                .collect::<Result<_>>()?;

            let mut errors: u32 = 0;

            let renderer =
                AnnotateSnippetsRenderer::new(Renderer::styled().decor_style(DecorStyle::Unicode));

            for id in ids {
                let arena = Bump::new();
                let diagnostics = DiagnosticEngine::new(&arena);

                let lexer = Lexer::new(map.get(id), &arena, &diagnostics);
                let parser = Parser::new(lexer, &arena, &diagnostics);

                let ast = parser.parse();

                if diagnostics.count() == 0 {
                    let analyzer = Analyzer::new(&arena, &diagnostics, &ast);
                    let _ = analyzer.analyze();
                }

                let rendered_diagnostics = diagnostics.render(&map, &ast.pool, &renderer);

                for render in rendered_diagnostics {
                    errors += 1;

                    anstream::println!("{}", render);
                }
            }

            if errors == 0 {
                return Ok(ExitCode::SUCCESS);
            }

            Ok(ExitCode::FAILURE)
        }
    }
}
