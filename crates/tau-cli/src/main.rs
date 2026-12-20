use std::{fs, process::ExitCode};

use annotate_snippets::{Renderer, renderer::DecorStyle};
use anyhow::{Context as _, Result};
use bumpalo::Bump;
use tau::{
    analyzer::Analyzer,
    diagnostics::{DiagnosticEngine, renderer::AnnotateSnippetsRenderer},
    lexer::Lexer,
    parser::Parser,
    source,
};

mod cli;

fn main() -> ExitCode {
    let args = cli::parse_args();

    match args.command {
        cli::Command::Check { paths } => {
            let mut map = source::Map::new();

            let ids: Box<[Result<_>]> = paths
                .iter()
                .map(|path| {
                    let text = Box::leak(
                        fs::read_to_string(path)
                            .with_context(|| {
                                format!("Failed to read source file: {}", path.display())
                            })?
                            .into_boxed_str(),
                    );

                    Ok(map.add(
                        path.to_str()
                            .context("Non UTF-8 file names are not allowed")?,
                        &*text,
                    ))
                })
                .collect();

            let renderer =
                AnnotateSnippetsRenderer::new(Renderer::styled().decor_style(DecorStyle::Unicode));

            let mut rendered_diagnostics = Vec::new();

            for id in ids {
                let id = match id {
                    Ok(id) => id,
                    Err(err) => {
                        anstream::eprintln!("{err:#}");

                        continue;
                    }
                };

                let arena = Bump::new();
                let diagnostics = DiagnosticEngine::new(&arena);

                let lexer = Lexer::new(map.get(id), &arena, &diagnostics);
                let parser = Parser::new(lexer, &arena, &diagnostics);

                let ast = parser.parse();

                if diagnostics.count() == 0 {
                    let analyzer = Analyzer::new(&arena, &diagnostics, &ast);
                    let _ = analyzer.analyze();
                }

                rendered_diagnostics
                    .extend_from_slice(&diagnostics.render(&map, &ast.pool, &renderer));
            }

            let has_errors = !rendered_diagnostics.is_empty();

            for render in rendered_diagnostics {
                anstream::eprintln!("{render}");
            }

            if has_errors {
                return ExitCode::SUCCESS;
            }

            ExitCode::FAILURE
        }
    }
}
