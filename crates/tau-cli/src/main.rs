use std::fs;

use annotate_snippets::{AnnotationKind, Level, Renderer, Snippet, renderer::DecorStyle};
use bumpalo::Bump;
use tau::{
    diagnostics::{DiagnosticEngine, Severity},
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

            let report: Box<[_]> = diagnostics
                .into_iter()
                .map(|diagnostic| {
                    match diagnostic.severity() {
                        Severity::Error | Severity::Fatal => Level::ERROR,
                    }
                    .primary_title(diagnostic.to_string())
                    .id(diagnostic.code().to_string())
                    .element({
                        let entry = map.entry_for(diagnostic.span().start);

                        Snippet::source(entry.text).path(&*entry.name).annotation(
                            AnnotationKind::Primary.span(map.localize(diagnostic.span()).into()),
                        )
                    })
                })
                .collect();

            let renderer = Renderer::styled().decor_style(DecorStyle::Unicode);

            anstream::println!("{}", renderer.render(&report));
        }
    }
}
