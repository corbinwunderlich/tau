mod common;

use assert2::check;
use indoc::indoc;

use crate::common::dump;

#[test]
fn string_literal() {
    check!(
        dump(r#""test""#)
            == indoc! {r#"
                0..6 Literal(String("test"))
                6..6 Eof
                ---
            "#}
    );

    check!(
        dump(r#""test\"""#)
            == indoc! {r#"
                0..8 Literal(String("test\""))
                8..8 Eof
                ---
            "#}
    );
}

#[test]
fn chraracter_literal() {
    check!(
        dump("'a'")
            == indoc! {r#"
                0..3 Literal(Character('a'))
                3..3 Eof
                ---
            "#}
    );

    check!(
        dump("'\\''")
            == indoc! {r#"
                0..4 Literal(Character('\''))
                4..4 Eof
                ---
            "#}
    );

    check!(
        dump("'\\n'")
            == indoc! {r#"
                0..4 Literal(Character('\n'))
                4..4 Eof
                ---
            "#}
    );

    check!(
        dump("'\\x2a'")
            == indoc! {r#"
                0..6 Literal(Character('*'))
                6..6 Eof
                ---
            "#}
    );

    check!(
        dump("''")
            == indoc! {r#"
                0..2 Invalid
                2..2 Eof
                ---
                error @ 0..2: empty character literal
            "#}
    );
}

#[test]
fn integer_literal() {
    check!(
        dump("358")
            == indoc! {r#"
                0..3 Literal(Integer(358))
                3..3 Eof
                ---
            "#}
    );

    check!(
        dump("0b100101")
            == indoc! {r#"
                0..8 Literal(Integer(37))
                8..8 Eof
                ---
            "#}
    );

    check!(
        dump("0o641")
            == indoc! {r#"
                0..5 Literal(Integer(417))
                5..5 Eof
                ---
            "#}
    );

    check!(
        dump("0x2b79")
            == indoc! {r#"
                0..6 Literal(Integer(11129))
                6..6 Eof
                ---
            "#}
    );
}

#[test]
fn word() {
    check!(
        dump("testident")
            == indoc! {r#"
                0..9 Identifier("testident")
                9..9 Eof
                ---
            "#}
    );

    check!(
        dump("Int")
            == indoc! {r#"
                0..3 Type("Int")
                3..3 Eof
                ---
            "#}
    );

    check!(
        dump("func")
            == indoc! {r#"
                0..4 Keyword(Func)
                4..4 Eof
                ---
            "#}
    );
}

#[test]
fn symbol() {
    check!(
        dump("/")
            == indoc! {r#"
                0..1 Symbol(ForwardSlash)
                1..1 Eof
                ---
            "#}
    );
}

#[test]
fn skip() {
    check!(
        dump("    ")
            == indoc! {r#"
                4..4 Eof
                ---
            "#}
    );

    check!(
        dump(indoc! {r#"
            # first comment
            # second comment
        "#}) == indoc! {r#"
            33..33 Eof
            ---
        "#}
    );
}
