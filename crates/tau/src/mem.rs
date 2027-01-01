#[derive(Clone, Copy)]
pub union Value {
    pub(crate) byte: u64,
    pub(crate) int: i64,
    pub(crate) bool: bool,
}

impl Default for Value {
    fn default() -> Self {
        Self { byte: 0 }
    }
}

impl From<u64> for Value {
    fn from(byte: u64) -> Self {
        Value { byte }
    }
}

impl From<i64> for Value {
    fn from(int: i64) -> Self {
        Value { int }
    }
}

impl From<bool> for Value {
    fn from(bool: bool) -> Self {
        Value { bool }
    }
}

pub trait Allocator {
    fn alloc_str(&mut self, string: &str) -> usize;

    #[must_use]
    fn get_str(&self, offset: usize) -> &str;
}
