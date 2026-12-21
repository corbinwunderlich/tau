use std::{fs, process::ExitCode};

use annotate_snippets::{Group, Level, Renderer, renderer::DecorStyle};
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

            let ids: Box<[Result<_, Box<_>>]> = paths
                .iter()
                .map(|path| {
                    let text = Box::leak(
                        fs::read_to_string(path)
                            .map_err(|err| {
                                Box::new(Group::with_title(Level::ERROR.primary_title(format!(
                                    "couldn't read `{}`: {err}",
                                    path.display(),
                                ))))
                            })?
                            .into_boxed_str(),
                    );

                    Ok(map.add(path.to_string_lossy(), &*text))
                })
                .collect();

            let renderer = Renderer::styled().decor_style(DecorStyle::Unicode);
            let diagnostics_renderer = AnnotateSnippetsRenderer::new(&renderer);
            let mut rendered_diagnostics = Vec::new();

            let mut errors = 0;

            for id in ids {
                let id = match id {
                    Ok(id) => id,
                    Err(err) => {
                        errors += 1;

                        anstream::eprintln!("{}\n", renderer.render(&[*err]));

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

                rendered_diagnostics.extend_from_slice(&diagnostics.render(
                    &map,
                    &ast.pool,
                    &diagnostics_renderer,
                ));

                if diagnostics.count() != 0 {
                    errors += 1;
                }
            }

            for render in rendered_diagnostics {
                anstream::eprintln!("{render}\n");
            }

            if errors == 0 {
                return ExitCode::SUCCESS;
            }

            anstream::eprintln!(
                "{}\n",
                renderer.render(&[Group::with_title(Level::ERROR.primary_title(format!(
                    "aborting due to {errors} previous error{}",
                    if errors > 1 { "s" } else { "" }
                )))])
            );

            ExitCode::FAILURE
        }
    }
}
