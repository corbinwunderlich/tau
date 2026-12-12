use crate::source;

pub struct Cursor<'src> {
    entry: &'src source::Entry<'src>,
    pos: source::Pos,
}

impl<'src> Cursor<'src> {
    pub const fn new(entry: &'src source::Entry) -> Self {
        Self {
            entry,
            pos: source::Pos::new(entry.start_offset),
        }
    }

    pub const fn pos(&self) -> source::Pos {
        self.pos
    }

    const fn normalized_offset(&self) -> usize {
        self.entry.normalize(self.pos).offset as usize
    }

    fn remaining(&self) -> Option<&str> {
        self.entry.text.get(self.normalized_offset()..)
    }

    fn nth(&self, n: usize) -> Option<char> {
        self.remaining()?.chars().nth(n)
    }

    pub fn current(&self) -> Option<char> {
        self.nth(0)
    }

    pub fn peek(&self) -> Option<char> {
        self.nth(1)
    }

    pub fn advance(&mut self) {
        self.advance_by(1);
    }

    pub fn advance_by(&mut self, count: u32) {
        for _ in 0..count {
            let Some(c) = self.current() else {
                break;
            };

            self.pos.offset += c.len_utf8() as u32;
        }
    }

    pub fn bump(&mut self) -> Option<char> {
        let c = self.current()?;

        self.advance();

        Some(c)
    }

    pub fn match_char(&mut self, expected: char) -> bool {
        if self.current().is_none_or(|c| c != expected) {
            return false;
        }

        self.advance();

        true
    }

    pub fn match_str(&mut self, expected: &str) -> bool {
        if self
            .remaining()
            .is_none_or(|rest| !rest.starts_with(expected))
        {
            return false;
        }

        self.advance_by(expected.chars().count() as u32);

        true
    }

    pub fn take_while(&mut self, predicate: impl Fn(char) -> bool) -> &'src str {
        let start = self.pos;

        while let Some(character) = self.current() {
            if !predicate(character) {
                break;
            }

            self.advance();
        }

        self.slice(start)
    }

    pub fn take_to(&mut self, character: char) -> &'src str {
        self.take_while(|c| c != character)
    }

    pub fn take_past(&mut self, character: char) -> &'src str {
        let start = self.pos;

        self.take_to(character);
        self.advance();

        self.slice(start)
    }

    pub fn take(&mut self, count: u32) -> &'src str {
        let start = self.pos;

        self.advance_by(count);

        self.slice(start)
    }

    pub fn slice(&self, from: source::Pos) -> &'src str {
        &self.entry.text[self.entry.normalize(from).offset as usize..self.normalized_offset()]
    }

    pub const fn span_from(&self, start: source::Pos) -> source::Span {
        source::Span::new(start, self.pos)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use assert2::check;

    #[test]
    fn test_current() {
        let entry = source::Entry::new_test("test");
        let cursor = Cursor::new(&entry);

        check!(let Some('t') = cursor.current());
    }

    #[test]
    fn test_peek() {
        let entry = source::Entry::new_test("test");
        let cursor = Cursor::new(&entry);

        check!(let Some('e') = cursor.peek());
    }

    #[test]
    fn test_advance() {
        let entry = source::Entry::new_test("tést");
        let mut cursor = Cursor::new(&entry);

        check!(let Some('t') = cursor.current());

        cursor.advance();

        check!(let Some('é') = cursor.current());

        check!(cursor.pos().offset == 1);
        cursor.advance_by(100);
        check!(cursor.pos().offset == 5);
    }

    #[test]
    fn test_match_char() {
        let entry = source::Entry::new_test("tést");
        let mut cursor = Cursor::new(&entry);

        check!(let Some('t') = cursor.current());

        cursor.advance();

        check!(cursor.match_char('é'));
    }

    #[test]
    fn test_match_str() {
        let entry = source::Entry::new_test("tést");
        let mut cursor = Cursor::new(&entry);

        check!(cursor.match_str("tést"));
        cursor.pos = source::Pos::default();

        check!(cursor.match_str("tés"));
        cursor.pos = source::Pos::default();

        check!(cursor.match_str("té"));
        cursor.pos = source::Pos::default();

        check!(cursor.match_str("t"));
    }

    #[test]
    fn test_take_while() {
        let entry = source::Entry::new_test("tést");
        let mut cursor = Cursor::new(&entry);

        check!(cursor.take_while(|_| true) == "tést");
    }

    #[test]
    fn test_take() {
        let entry = source::Entry::new_test("tést");
        let mut cursor = Cursor::new(&entry);

        check!(cursor.take(3) == "tés");
    }

    #[test]
    fn test_slice() {
        let entry = source::Entry::new_test("tést");
        let mut cursor = Cursor::new(&entry);

        let start = cursor.pos();

        cursor.advance_by(3);

        check!(cursor.slice(start) == "tés");
    }
}
