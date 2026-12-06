mod common;

use assert2::check;
use indoc::indoc;
use tau::ast::Dump;

use crate::common::parse;

fn dump<'src>(text: impl Into<&'src str>) -> String {
    let (_, ast, pool, diagnostics) = parse(text);

    format!("{}\n---\n{}", Dump::new(&ast, &pool), diagnostics)
}

#[test]
fn invalid() {
    check!(
        dump("1")
            == indoc! {"
                (ast)
                ---
                error[unexpected_token] @ 1..1: expected `=` or `;`, found end of file
            "}
    );
}

#[test]
fn recurse() {
    check!(
        dump(&*"(".repeat(5000))
            == indoc! {"
                (ast)
                ---
                fatal[max_depth_exceeded] @ 127..128: syntax depth exceeded maximum of 128
            "}
    );
}

#[test]
fn block() {
    check!(
        dump("{}")
            == indoc! {"
                (ast (block))
                ---
            "}
    );

    check!(
        dump("{")
            == indoc! {"
                (ast)
                ---
                error[unexpected_token] @ 1..1: expected `}`, found end of file
            "}
    );

    check!(
        dump("{1; 2;}")
            == indoc! {"
                (ast (block (integer 1) (integer 2)))
                ---
            "}
    );

    check!(
        dump("{1}")
            == indoc! {"
                (ast)
                ---
                error[unexpected_token] @ 2..3: expected `=` or `;`, found `}`
                error[unexpected_token] @ 3..3: expected `}`, found end of file
            "}
    );
}

#[test]
fn function_decl() {
    check!(
        dump("func void() {}")
            == indoc! {"
                (ast (func void (block)))
                ---
            "}
    );

    check!(
        dump("func Void() {}")
            == indoc! {"
                (ast)
                ---
                error[unexpected_token] @ 5..9: expected identifier, found type
            "}
    );

    check!(
        dump("func add(a Number, b Number) Number {}")
            == indoc! {"
                (ast (func add (a Number) (b Number) Number (block)))
                ---
            "}
    );

    check!(
        dump("func add(a number, b Number) Number {}")
            == indoc! {"
                (ast)
                ---
                error[unexpected_token] @ 11..17: expected type, found identifier
            "}
    );
}

#[test]
fn var_decl() {
    check!(
        dump("var i Number;")
            == indoc! {"
                (ast (var i Number))
                ---
            "}
    );

    check!(
        dump("var i Number = 0;")
            == indoc! {"
                (ast (var i Number = (integer 0)))
                ---
            "}
    );
}

#[test]
fn return_stmt() {
    check!(
        dump("return;")
            == indoc! {"
                (ast (return))
                ---
            "}
    );

    check!(
        dump("return 0;")
            == indoc! {"
                (ast (return (integer 0)))
                ---
            "}
    );
}

#[test]
fn assignment() {
    check!(
        dump("i = 0;")
            == indoc! {"
                (ast (assign (ident i) = (integer 0)))
                ---
            "}
    );
}

#[test]
fn precedence() {
    check!(
        dump("i = 3 + 4 * 5 % 6 - 8 / 2 / 2 > 10 - 4 - 3 == 7 >= 2 * 3 != 5;")
            == indoc! {"
            (ast (assign (ident i) = (!= (>= (== (> (- (+ (integer 3) (% (* (integer 4) (integer 5)) (integer 6))) (/ (/ (integer 8) (integer 2)) (integer 2))) (- (- (integer 10) (integer 4)) (integer 3))) (integer 7)) (* (integer 2) (integer 3))) (integer 5))))
            ---
        "}
    );
}

#[test]
fn call() {
    check!(
        dump("void();")
            == indoc! {"
                (ast (call (ident void)))
                ---
            "}
    );

    check!(
        dump("add(1, 2);")
            == indoc! {"
                (ast (call (ident add) (integer 1) (integer 2)))
                ---
            "}
    );

    check!(
        dump(r#"(curry)("test")(2);"#)
            == indoc! {"
                (ast (call (call (group (ident curry)) (string test)) (integer 2)))
                ---
            "}
    );
}
