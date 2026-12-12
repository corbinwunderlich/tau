use std::{fs, process};

use annotate_snippets::{Renderer, renderer::DecorStyle};
use bumpalo::Bump;
use tau::{
    diagnostics::{DiagnosticEngine, renderer::AnnotateSnippetsRenderer},
    lexer::Lexer,
    parser::Parser,
    source,
};

mod cli;

fn main() {
    let args = cli::parse_args();

    match args.command {
        cli::Command::Check { paths } => {
            let mut map = source::Map::new();

            let ids: Box<[_]> = paths
                .iter()
                .map(|path| {
                    let text = Box::leak(
                        fs::read_to_string(path)
                            .expect("file not found")
                            .into_boxed_str(),
                    );

                    map.add(path.to_str().expect("invalid file name"), &*text)
                })
                .collect();

            for path in &paths {
                let text = Box::leak(
                    fs::read_to_string(path)
                        .expect("file not found")
                        .into_boxed_str(),
                );

                map.add(path.to_str().expect("invalid file name"), &*text);
            }

            let arena = Bump::new();

            let diagnostics = DiagnosticEngine::new(&arena);

            for id in ids {
                let lexer = Lexer::new(map.get(id), &arena, &diagnostics);
                let parser = Parser::new(lexer, &arena, &diagnostics);

                let _ = parser.parse();
            }

            let code = if diagnostics.is_err() {
                exitcode::DATAERR
            } else {
                exitcode::OK
            };

            let render = diagnostics.render(
                &map,
                &AnnotateSnippetsRenderer::new(Renderer::styled().decor_style(DecorStyle::Unicode)),
            );

            anstream::println!("{}", render.join("\n"));

            process::exit(code);
        }
    }
}
