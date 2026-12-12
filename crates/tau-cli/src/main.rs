use std::{fs, process::ExitCode};

use annotate_snippets::{Renderer, renderer::DecorStyle};
use anyhow::{Context as _, Result};
use bumpalo::Bump;
use tau::{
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

            let arena = Bump::new();

            let diagnostics = DiagnosticEngine::new(&arena);

            for id in ids {
                let lexer = Lexer::new(map.get(id), &arena, &diagnostics);
                let parser = Parser::new(lexer, &arena, &diagnostics);

                let _ = parser.parse();
            }

            let rendered_diagnostics = diagnostics.render(
                &map,
                &AnnotateSnippetsRenderer::new(Renderer::styled().decor_style(DecorStyle::Unicode)),
            );

            if rendered_diagnostics.is_empty() {
                return Ok(ExitCode::SUCCESS);
            }

            for render in rendered_diagnostics {
                anstream::println!("{}", render);
            }

            Ok(ExitCode::FAILURE)
        }
    }
}
