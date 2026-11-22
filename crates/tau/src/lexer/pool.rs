pub type Index = lasso::Spur;

#[derive(Default)]
pub struct Pool {
    identifiers: lasso::Rodeo,
    strings: lasso::Rodeo,
}

impl Pool {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert_identifier(&mut self, identifier: impl AsRef<str>) -> Index {
        self.identifiers.get_or_intern(identifier)
    }

    pub fn resolve_identifier(&self, index: &Index) -> &str {
        self.identifiers.resolve(index)
    }

    pub fn insert_string(&mut self, string: impl AsRef<str>) -> Index {
        self.strings.get_or_intern(string)
    }

    pub fn resolve_string(&self, index: &Index) -> &str {
        self.strings.resolve(index)
    }
}
