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
mod repl;

static RENDERER: Renderer = Renderer::styled().decor_style(DecorStyle::Unicode);
static DIAGNOSTICS_RENDERER: AnnotateSnippetsRenderer = AnnotateSnippetsRenderer::new(&RENDERER);

fn main() -> ExitCode {
    let args = cli::parse_args();

    match args.command {
        cli::Command::Repl => repl::run(),
        cli::Command::Check { paths } => {
            let mut map = source::Map::new();

            let ids: Box<[Result<_, Box<_>>]> = paths
                .iter()
                .map(|path| {
                    let text = fs::read_to_string(path).map_err(|err| {
                        Box::new(Group::with_title(Level::ERROR.primary_title(format!(
                            "couldn't read `{}`: {err}",
                            path.display(),
                        ))))
                    })?;

                    Ok(map.add(path.to_string_lossy(), text))
                })
                .collect();

            let mut rendered_diagnostics = Vec::new();

            let mut errors = 0;

            for id in ids {
                let id = match id {
                    Ok(id) => id,
                    Err(err) => {
                        errors += 1;

                        anstream::eprintln!("{}\n", RENDERER.render(&[*err]));

                        continue;
                    }
                };

                let arena = Bump::new();
                let diagnostics = DiagnosticEngine::new(&arena);

                let lexer = Lexer::without_natives(map.get(id), &arena, &diagnostics);
                let parser = Parser::new(lexer, &arena, &diagnostics);

                let ast = parser.parse();

                if !diagnostics.is_err() {
                    let analyzer = Analyzer::without_natives(&arena, &diagnostics, &ast);
                    let _ = analyzer.analyze();
                }

                rendered_diagnostics.extend_from_slice(&diagnostics.render(
                    &map,
                    &ast.pool,
                    &DIAGNOSTICS_RENDERER,
                ));

                errors += diagnostics.count();
            }

            for render in rendered_diagnostics {
                anstream::eprintln!("{render}\n");
            }

            if errors == 0 {
                return ExitCode::SUCCESS;
            }

            anstream::eprintln!(
                "{}\n",
                RENDERER.render(&[Group::with_title(Level::ERROR.primary_title(format!(
                    "aborting due to {errors} previous error{}",
                    if errors > 1 { "s" } else { "" }
                )))])
            );

            ExitCode::FAILURE
        }
    }
}
