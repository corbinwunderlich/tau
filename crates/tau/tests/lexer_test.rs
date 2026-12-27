#![allow(clippy::too_many_lines)]

mod common;

use annotate_snippets::{Renderer, renderer::DecorStyle};
use expect_test::expect;
use indoc::indoc;
use tau::{diagnostics::renderer::AnnotateSnippetsRenderer, lexer::token::Dump};

use crate::common::lex;

fn dump<'src>(text: impl Into<&'src str>) -> String {
    let (map, pool, diagnostics, tokens) = lex(text);
    format!(
        "{}---\n{}",
        Dump::new(&tokens, &pool),
        diagnostics
            .render(
                map,
                &pool,
                &AnnotateSnippetsRenderer::new(&Renderer::plain().decor_style(DecorStyle::Unicode))
            )
            .into_iter()
            .map(|render| format!("{render}\n"))
            .collect::<Box<str>>()
    )
}

#[test]
fn string_literal() {
    expect![[r#"
        0..6 String("test")
        6..6 Eof
        ---
    "#]]
    .assert_eq(&dump(r#""test""#));

    expect![[r#"
        0..8 String("test\"")
        8..8 Eof
        ---
    "#]]
    .assert_eq(&dump(r#""test\"""#));

    expect![[r#"
        0..4 String("\0")
        5..9 String("\n")
        10..14 String("\t")
        15..19 String("\r")
        20..24 String("\\")
        25..29 String("\"")
        29..29 Eof
        ---
    "#]]
    .assert_eq(&dump(r#""\0" "\n" "\t" "\r" "\\" "\"""#));

    expect![[r#"
        0..4 Invalid
        4..4 Eof
        ---
        error[bad_escape_sequence]: bad escape sequence
          ╭▸ :1:1
          │
        1 │ "\f"
          ╰╴━━━━
    "#]]
    .assert_eq(&dump(r#""\f""#));

    expect![[r#"
        0..6 String("*")
        6..6 Eof
        ---
        "#]]
    .assert_eq(&dump(r#""\x2a""#));

    expect![[r#"
        0..2 Invalid
        2..2 Eof
        ---
        error[unterminated_escape_sequence]: unterminated escape sequence
          ╭▸ :1:1
          │
        1 │ "\
          ╰╴━━
    "#]]
    .assert_eq(&dump(r#""\"#));

    expect![[r#"
        0..6 Invalid
        6..6 Eof
        ---
        error[invalid_hex_escape_sequence]: invalid hex escape sequence
          ╭▸ :1:1
          │
        1 │ "\xfg"
          │ ━━━━━━
          │
          ╰ note: hex escape sequences can only contain digits and case-insensitive letters A through F
    "#]]
    .assert_eq(&dump(r#""\xfg""#));

    expect![[r#"
        0..6 Invalid
        6..6 Eof
        ---
        error[hex_escape_sequence_too_large]: hex escape sequence is too large
          ╭▸ :1:1
          │
        1 │ "\x80"
          │ ━━━━━━
          │
          ╰ note: the maximum size for hex escape sequences is 0x7F, or 127
    "#]]
    .assert_eq(&dump(r#""\x80""#));

    expect![[r#"
        0..5 Invalid
        5..5 Eof
        ---
        error[unterminated_string]: expected terminating `"`, found the end of the file
          ╭▸ :1:1
          │
        1 │ "test
          │ ━━━━━
          │
          ╰ help: insert the missing terminating quote at the end of the string
    "#]]
    .assert_eq(&dump(r#""test"#));
}

#[test]
fn integer_literal() {
    expect![["
        0..3 Integer(358)
        3..3 Eof
        ---
    "]]
    .assert_eq(&dump("358"));

    expect![["
        0..4 Integer(358)
        4..4 Eof
        ---
    "]]
    .assert_eq(&dump("0358"));

    expect![["
        0..8 Integer(37)
        8..8 Eof
        ---
    "]]
    .assert_eq(&dump("0b100101"));

    expect![["
        0..5 Integer(417)
        5..5 Eof
        ---
    "]]
    .assert_eq(&dump("0o641"));

    expect![["
        0..6 Integer(11129)
        6..6 Eof
        ---
    "]]
    .assert_eq(&dump("0x2b79"));

    expect![[r#"
        0..2 Invalid
        2..2 Eof
        ---
        error[integer_literal_missing_digits]: integer literal is missing digits
          ╭▸ :1:1
          │
        1 │ 0x
          │ ━━
          │
          ├ note: an integer literal cannot just contain a radix prefix
          ╰ help: add some digits
    "#]]
    .assert_eq(&dump("0x"));

    expect![[r#"
        0..7 Invalid
        7..7 Eof
        ---
        error[misplaced_underscore_in_integer_literal]: integer literal contains misplaced underscore
          ╭▸ :1:1
          │
        1 │ 0x_2b79
          │ ━━━━━━━
          │
          ╰ note: an underscore may only appear between digits, and only one underscore is allowed consecutively
    "#]]
    .assert_eq(&dump("0x_2b79"));

    expect![[r#"
        0..7 Integer(11129)
        7..7 Eof
        ---
    "#]]
    .assert_eq(&dump("0x2_b79"));

    expect![[r#"
        0..8 Invalid
        8..8 Eof
        ---
        error[misplaced_underscore_in_integer_literal]: integer literal contains misplaced underscore
          ╭▸ :1:1
          │
        1 │ 0x2__b79
          │ ━━━━━━━━
          │
          ╰ note: an underscore may only appear between digits, and only one underscore is allowed consecutively
    "#]]
    .assert_eq(&dump("0x2__b79"));

    expect![[r#"
        0..7 Invalid
        7..7 Eof
        ---
        error[misplaced_underscore_in_integer_literal]: integer literal contains misplaced underscore
          ╭▸ :1:1
          │
        1 │ 0x2b79_
          │ ━━━━━━━
          │
          ╰ note: an underscore may only appear between digits, and only one underscore is allowed consecutively
    "#]]
    .assert_eq(&dump("0x2b79_"));

    expect![[r#"
        0..5 Invalid
        5..5 Eof
        ---
        error[bad_hex_integer_literal]: bad hexadecimal integer literal
          ╭▸ :1:1
          │
        1 │ 0xZzz
          │ ━━━━━
          │
          ╰ note: hexadecimal integer literals may only contain digits and case-insensitive letters A through F
    "#]]
    .assert_eq(&dump("0xZzz"));

    expect![[r#"
        0..5 Invalid
        5..5 Eof
        ---
        error[bad_decimal_integer_literal]: bad decimal integer literal
          ╭▸ :1:1
          │
        1 │ 11abc
          │ ━━━━━
          │
          ╰ note: decimal integer literals may only contain digits
    "#]]
    .assert_eq(&dump("11abc"));

    expect![[r#"
        0..4 Invalid
        4..4 Eof
        ---
        error[bad_octal_integer_literal]: bad octal integer literal
          ╭▸ :1:1
          │
        1 │ 0o88
          │ ━━━━
          │
          ╰ note: octal integer literals may only contain digits 0 through 7
    "#]]
    .assert_eq(&dump("0o88"));

    expect![[r#"
        0..4 Invalid
        4..4 Eof
        ---
        error[bad_binary_integer_literal]: bad binary integer literal
          ╭▸ :1:1
          │
        1 │ 0b22
          │ ━━━━
          │
          ╰ note: binary integer literals may only contain 0 and 1
    "#]]
    .assert_eq(&dump("0b22"));

    expect![[r#"
        0..18 Invalid
        18..18 Eof
        ---
        error[integer_literal_too_large]: integer literal is too large
          ╭▸ :1:1
          │
        1 │ 0x8000000000000000
          │ ━━━━━━━━━━━━━━━━━━
          │
          ╰ note: integer literals must fit in a signed 64-bit integer, and thus have a max size of 2^63 - 1
    "#]]
    .assert_eq(&dump("0x8000000000000000"));
}

#[test]
fn word() {
    expect![[r#"
        0..10 Identifier("test_ident")
        10..10 Eof
        ---
        "#]]
    .assert_eq(&dump("test_ident"));

    expect![[r#"
        0..3 Identifier("中")
        3..3 Eof
        ---
    "#]]
    .assert_eq(&dump("中"));

    expect![[r#"
        0..9 Type("Test_Type")
        9..9 Eof
        ---
        "#]]
    .assert_eq(&dump("Test_Type"));

    expect![["
        0..4 Func
        4..4 Eof
        ---
    "]]
    .assert_eq(&dump("func"));
}

#[test]
fn symbol() {
    expect![["
        0..1 Plus
        1..2 Minus
        2..3 Asterisk
        3..4 ForwardSlash
        4..4 Eof
        ---
    "]]
    .assert_eq(&dump("+-*/"));

    expect![[r#"
        0..1 Invalid
        1..1 Eof
        ---
        error[invalid_token]: invalid token
          ╭▸ :1:1
          │
        1 │ ~
          ╰╴━
    "#]]
    .assert_eq(&dump("~"));

    expect![[r#"
        0..1 Invalid
        1..1 Eof
        ---
        error[bang_instead_of_not]: invalid token `!`
          ╭▸ :1:1
          │
        1 │ !
          │ ━
          │
          ├ note: C-style languages use `!` as the negation operator; tau uses the `not` keyword
          ╰ help: use the `not` keyword instead of `!`
    "#]]
    .assert_eq(&dump("!"));
}

#[test]
fn skip() {
    expect![["
        4..4 Eof
        ---
    "]]
    .assert_eq(&dump("    "));

    expect![["
        33..33 Eof
        ---
    "]]
    .assert_eq(&dump(indoc! {"
        # first comment
        # second comment
    "}));
}
