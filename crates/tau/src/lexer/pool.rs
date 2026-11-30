pub type Index = lasso::Spur;

pub struct Lexing {
    identifiers: lasso::Rodeo,
    strings: lasso::Rodeo,
}

pub struct Resolved {
    identifiers: lasso::RodeoResolver,
    strings: lasso::RodeoResolver,
}

pub struct Pool<State>(State);

impl Default for Pool<Lexing> {
    fn default() -> Self {
        Self::new()
    }
}

impl Pool<Lexing> {
    #[must_use]
    pub fn new() -> Self {
        Self(Lexing {
            identifiers: lasso::Rodeo::new(),
            strings: lasso::Rodeo::new(),
        })
    }

    pub fn insert_identifier(&mut self, identifier: impl AsRef<str>) -> Index {
        self.0.identifiers.get_or_intern(identifier)
    }

    pub fn insert_string(&mut self, string: impl AsRef<str>) -> Index {
        self.0.strings.get_or_intern(string)
    }

    #[must_use]
    pub fn resolve(self) -> Pool<Resolved> {
        Pool(Resolved {
            identifiers: self.0.identifiers.into_resolver(),
            strings: self.0.strings.into_resolver(),
        })
    }
}

impl Pool<Resolved> {
    #[must_use]
    pub fn resolve_identifier(&self, index: &Index) -> &str {
        self.0.identifiers.resolve(index)
    }

    #[must_use]
    pub fn resolve_string(&self, index: &Index) -> &str {
        self.0.strings.resolve(index)
    }
}
