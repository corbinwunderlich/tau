pub type Index = lasso::Spur;

pub struct Lexing(lasso::Rodeo);
pub struct Resolved(lasso::RodeoResolver);

pub struct Pool<State>(State);

impl Default for Pool<Lexing> {
    fn default() -> Self {
        Self::new()
    }
}

impl Pool<Lexing> {
    #[must_use]
    pub fn new() -> Self {
        Self(Lexing(lasso::Rodeo::new()))
    }

    pub fn insert(&mut self, identifier: impl AsRef<str>) -> Index {
        self.0.0.get_or_intern(identifier)
    }

    #[must_use]
    pub fn resolve(self) -> Pool<Resolved> {
        Pool(Resolved(self.0.0.into_resolver()))
    }
}

impl Pool<Resolved> {
    #[must_use]
    pub fn resolve(&self, index: &Index) -> &str {
        self.0.0.resolve(index)
    }
}
