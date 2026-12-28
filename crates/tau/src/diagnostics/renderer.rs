use alloc::boxed::Box;

use crate::{
    diagnostics::Diagnostic,
    lexer::pool::{self, Pool},
    source,
};

pub trait Renderer {
    fn render(
        &self,
        map: &source::Map,
        pool: &Pool<pool::Resolved>,
        diagnostic: &dyn Diagnostic,
    ) -> Box<str>;
}

#[cfg(feature = "annotate-snippets")]
mod annotate_snippets_renderer {
    use super::{Box, Diagnostic, Pool, Renderer, pool, source};
    use crate::diagnostics::Severity;
    use annotate_snippets::{AnnotationKind, Level, Snippet};

    pub struct AnnotateSnippetsRenderer<'a>(&'a annotate_snippets::Renderer);

    impl<'a> AnnotateSnippetsRenderer<'a> {
        #[must_use]
        pub const fn new(renderer: &'a annotate_snippets::Renderer) -> Self {
            Self(renderer)
        }
    }

    impl Renderer for AnnotateSnippetsRenderer<'_> {
        fn render(
            &self,
            map: &source::Map,
            pool: &Pool<pool::Resolved>,
            diagnostic: &dyn Diagnostic,
        ) -> Box<str> {
            let report = match diagnostic.severity() {
                Severity::Error | Severity::Fatal => Level::ERROR
                    .primary_title(diagnostic.msg(pool))
                    .id(diagnostic.code().name)
                    .elements(
                        diagnostic
                            .spans()
                            .first()
                            .into_iter()
                            .map(|span| map.entry_for(span.start))
                            .map(|entry| {
                                Snippet::source(entry.text.as_ref())
                                    .path(entry.name.as_ref())
                                    .annotations(diagnostic.spans().into_iter().map(|span| {
                                        AnnotationKind::Primary.span(map.localize(span).into())
                                    }))
                                    .annotations(diagnostic.labels().into_iter().map(|label| {
                                        AnnotationKind::Context
                                            .span(map.localize(label.span).into())
                                            .label(label.message)
                                    }))
                            }),
                    )
                    .elements(
                        diagnostic
                            .note()
                            .into_iter()
                            .map(|note| Level::NOTE.message(note)),
                    )
                    .elements(
                        diagnostic
                            .help()
                            .into_iter()
                            .map(|note| Level::HELP.message(note)),
                    ),
            };

            self.0.render(&[report]).into_boxed_str()
        }
    }
}

#[cfg(feature = "annotate-snippets")]
pub use annotate_snippets_renderer::*;
