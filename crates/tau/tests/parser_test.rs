#![allow(clippy::too_many_lines)]

mod common;

use annotate_snippets::{Renderer, renderer::DecorStyle};
use expect_test::expect;
use indoc::indoc;
use tau::{ast::Dump, diagnostics::renderer::AnnotateSnippetsRenderer};

use crate::common::parse;

fn dump<'src>(text: impl Into<&'src str>) -> String {
    let (_, ast, map, diagnostics) = parse(text);
    format!(
        "{}\n---\n{}",
        Dump::new(&ast, &ast.pool),
        diagnostics
            .render(
                map,
                &ast.pool,
                &AnnotateSnippetsRenderer::new(&Renderer::plain().decor_style(DecorStyle::Unicode))
            )
            .into_iter()
            .map(|render| format!("{render}\n"))
            .collect::<Box<str>>()
    )
}

#[test]
fn invalid() {
    expect![[r#"
        (ast (var i Number = (integer 0)))
        ---
        error[unexpected_token]: expected expression, found `}`
          ╭▸ :1:1
          │
        1 │ } var i Number = 0
          ╰╴━
    "#]]
    .assert_eq(&dump("} var i Number = 0"));

    expect![[r#"
        (ast)
        ---
        error[unexpected_token]: expected expression, found `}`
          ╭▸ :1:1
          │
        1 │ }} var i Number
          ╰╴━
        error[unexpected_token]: expected expression, found `}`
          ╭▸ :1:2
          │
        1 │ }} var i Number
          ╰╴ ━
        error[unexpected_token]: expected `=`, found the end of the file
          ╭▸ :1:16
          │
        1 │ }} var i Number
          ╰╴               ━
    "#]]
    .assert_eq(&dump("}} var i Number"));

    expect![[r#"
        (ast)
        ---
        error[invalid_token]: invalid token
          ╭▸ :1:1
          │
        1 │ $$$$$$$$$$$$$$$$$$$$
          ╰╴━
        error[invalid_token]: invalid token
          ╭▸ :1:2
          │
        1 │ $$$$$$$$$$$$$$$$$$$$
          ╰╴ ━
        error[invalid_token]: invalid token
          ╭▸ :1:3
          │
        1 │ $$$$$$$$$$$$$$$$$$$$
          ╰╴  ━
        error[invalid_token]: invalid token
          ╭▸ :1:4
          │
        1 │ $$$$$$$$$$$$$$$$$$$$
          ╰╴   ━
        error[invalid_token]: invalid token
          ╭▸ :1:5
          │
        1 │ $$$$$$$$$$$$$$$$$$$$
          ╰╴    ━
        error[invalid_token]: invalid token
          ╭▸ :1:6
          │
        1 │ $$$$$$$$$$$$$$$$$$$$
          ╰╴     ━
        error[invalid_token]: invalid token
          ╭▸ :1:7
          │
        1 │ $$$$$$$$$$$$$$$$$$$$
          ╰╴      ━
        error[invalid_token]: invalid token
          ╭▸ :1:8
          │
        1 │ $$$$$$$$$$$$$$$$$$$$
          ╰╴       ━
        error[invalid_token]: invalid token
          ╭▸ :1:9
          │
        1 │ $$$$$$$$$$$$$$$$$$$$
          ╰╴        ━
        error[invalid_token]: invalid token
          ╭▸ :1:10
          │
        1 │ $$$$$$$$$$$$$$$$$$$$
          ╰╴         ━
        error[invalid_token]: invalid token
          ╭▸ :1:11
          │
        1 │ $$$$$$$$$$$$$$$$$$$$
          ╰╴          ━
        error[invalid_token]: invalid token
          ╭▸ :1:12
          │
        1 │ $$$$$$$$$$$$$$$$$$$$
          ╰╴           ━
        error[invalid_token]: invalid token
          ╭▸ :1:13
          │
        1 │ $$$$$$$$$$$$$$$$$$$$
          ╰╴            ━
        error[invalid_token]: invalid token
          ╭▸ :1:14
          │
        1 │ $$$$$$$$$$$$$$$$$$$$
          ╰╴             ━
        error[invalid_token]: invalid token
          ╭▸ :1:15
          │
        1 │ $$$$$$$$$$$$$$$$$$$$
          ╰╴              ━
        error[invalid_token]: invalid token
          ╭▸ :1:16
          │
        1 │ $$$$$$$$$$$$$$$$$$$$
          ╰╴               ━
        error[invalid_token]: invalid token
          ╭▸ :1:17
          │
        1 │ $$$$$$$$$$$$$$$$$$$$
          ╰╴                ━
        error[invalid_token]: invalid token
          ╭▸ :1:18
          │
        1 │ $$$$$$$$$$$$$$$$$$$$
          ╰╴                 ━
        error[invalid_token]: invalid token
          ╭▸ :1:19
          │
        1 │ $$$$$$$$$$$$$$$$$$$$
          ╰╴                  ━
        error[invalid_token]: invalid token
          ╭▸ :1:20
          │
        1 │ $$$$$$$$$$$$$$$$$$$$
          ╰╴                   ━
    "#]]
    .assert_eq(&dump(&*"$".repeat(20)));
}

#[test]
fn recurse() {
    expect![[r#"
        (ast)
        ---
        error[max_depth_exceeded]: syntax depth exceeded maximum of 128
          ╭▸ :1:128
          │
        1 │ (((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((…
          ╰╴                                                                                                                               ━
    "#]]
    .assert_eq(&dump(&*"(".repeat(5000)));
}

#[test]
fn block() {
    expect![[r#"
        (ast (block))
        ---
    "#]]
    .assert_eq(&dump("{}"));

    expect![[r#"
        (ast)
        ---
        error[unexpected_token]: expected `}`, found the end of the file
          ╭▸ :1:2
          │
        1 │ {
          ╰╴ ━
    "#]]
    .assert_eq(&dump("{"));

    expect![[r#"
        (ast (block (integer 1) (integer 2)))
        ---
    "#]]
    .assert_eq(&dump("{1 2}"));
}

#[test]
fn branching() {
    expect![[r#"
        (ast (if (branch if (bool true) then (block))))
        ---
    "#]]
    .assert_eq(&dump("if true {}"));

    expect![[r#"
        (ast (if (branch if (integer 1) then (block)) (branch if (bool false) then (block)) (branch if (integer 2) then (block)) else (block)))
        ---
    "#]]
    .assert_eq(&dump("if 1 {} else if false {} else if 2 {} else {}"));

    expect![[r#"
        (ast (var i Int = (integer 0)))
        ---
        error[unexpected_token]: expected expression, found `{`
          ╭▸ :1:4
          │
        1 │ if { } var i Int = 0
          ╰╴   ━
    "#]]
    .assert_eq(&dump("if { } var i Int = 0"));
}

#[test]
fn while_loop() {
    expect![[r#"
        (ast (while (bool true) (block)))
        ---
    "#]]
    .assert_eq(&dump("while true {}"));

    expect![[r#"
        (ast)
        ---
        error[unexpected_token]: expected `{`, found the end of the file
          ╭▸ :1:11
          │
        1 │ while true
          ╰╴          ━
    "#]]
    .assert_eq(&dump("while true"));

    expect![[r#"
        (ast)
        ---
        error[unexpected_token]: expected expression, found the end of the file
          ╭▸ :1:6
          │
        1 │ while
          ╰╴     ━
    "#]]
    .assert_eq(&dump("while"));

    // the parser should pass this, but the semantic analyzer should not
    expect![[r#"
        (ast (ident whlie) (bool true) (block))
        ---
    "#]]
    .assert_eq(&dump("whlie true { }"));

    expect![[r#"
        (ast (var i Int = (integer 0)))
        ---
        error[unexpected_token]: expected expression, found `{`
          ╭▸ :1:7
          │
        1 │ while { } var i Int = 0
          ╰╴      ━
    "#]]
    .assert_eq(&dump("while { } var i Int = 0"));
}

#[test]
fn function_decl() {
    expect![[r#"
        (ast (func void (block)))
        ---
    "#]]
    .assert_eq(&dump("func void() {}"));

    expect![[r#"
        (ast (func outer (block (call (ident inner) ()) (block))))
        ---
        error[unexpected_token]: expected expression, found `func`
          ╭▸ :2:5
          │
        2 │     func inner() {}
          ╰╴    ━━━━
    "#]]
    .assert_eq(&dump(indoc! {"
        func outer() {
            func inner() {}
        }
    "}));

    expect![[r#"
        (ast)
        ---
        error[unexpected_token]: expected an identifier, found a type
          ╭▸ :1:6
          │
        1 │ func Void() {}
          ╰╴     ━━━━
    "#]]
    .assert_eq(&dump("func Void() {}"));

    expect![[r#"
        (ast (func add (a Number) (b Number) Number (block)))
        ---
    "#]]
    .assert_eq(&dump("func add(a Number, b Number) Number {}"));

    expect![[r#"
        (ast)
        ---
        error[unexpected_token]: expected a type, found an identifier
          ╭▸ :1:12
          │
        1 │ func add(a number, b Number) Number {}
          ╰╴           ━━━━━━
    "#]]
    .assert_eq(&dump("func add(a number, b Number) Number {}"));

    expect![[r#"
        (ast (func f (block)) (var y Int = (integer 0)) (var z Int = (integer 0)))
        ---
        error[unexpected_token]: expected a type, found `}`
          ╭▸ :1:18
          │
        1 │ func f() { var x } var y Int = 0 var z Int = 0
          ╰╴                 ━
    "#]]
    .assert_eq(&dump("func f() { var x } var y Int = 0 var z Int = 0"));

    expect![[r#"
        (ast (func f (block)) (var i Int = (integer 0)))
        ---
        error[unexpected_token]: expected expression, found `}`
          ╭▸ :1:24
          │
        1 │ func f() { var i Int = } var i Int = 0
          ╰╴                       ━
    "#]]
    .assert_eq(&dump("func f() { var i Int = } var i Int = 0"));
}

#[test]
fn var_decl() {
    expect![[r#"
        (ast)
        ---
        error[unexpected_token]: expected `=`, found the end of the file
          ╭▸ :1:13
          │
        1 │ var i Number
          ╰╴            ━
    "#]]
    .assert_eq(&dump("var i Number"));

    expect![[r#"
        (ast (var i Number = (integer 0)))
        ---
    "#]]
    .assert_eq(&dump("var i Number = 0"));

    expect![[r#"
        (ast (var i Number = (if (branch if (integer 1) then (block (integer 1))) else (block (integer 0)))))
        ---
    "#]]
    .assert_eq(&dump("var i Number = if 1 { 1 } else { 0 }"));
}

#[test]
fn return_stmt() {
    expect![[r#"
        (ast (block (return)))
        ---
    "#]]
    .assert_eq(&dump("{ return }"));

    expect![[r#"
        (ast (block (empty) (empty) (empty) (empty) (return (integer 0))))
        ---
    "#]]
    .assert_eq(&dump("{;;;;return 0;;;;;;;;}"));

    expect![[r#"
        (ast (block (return (call (ident call) ()))))
        ---
    "#]]
    .assert_eq(&dump(indoc! {"
        {
            return
                call()
        }
    "}));

    expect![[r#"
        (ast (block))
        ---
        error[unexpected_token]: expected expression, found `+`
          ╭▸ :1:10
          │
        1 │ { return + }
          ╰╴         ━
    "#]]
    .assert_eq(&dump("{ return + }"));

    expect![[r#"
        (ast (block))
        ---
        error[invalid_token]: invalid token
          ╭▸ :1:10
          │
        1 │ { return $ }
          ╰╴         ━
    "#]]
    .assert_eq(&dump("{ return $ }"));

    expect![[r#"
        (ast (block))
        ---
        error[invalid_token]: invalid token
          ╭▸ :1:10
          │
        1 │ { return $ 1 }
          ╰╴         ━
    "#]]
    .assert_eq(&dump("{ return $ 1 }"));
}

#[test]
fn assignment() {
    expect![[r#"
        (ast (assign (ident i) = (integer 0)))
        ---
    "#]]
    .assert_eq(&dump("i = 0"));
}

#[test]
fn logical() {
    expect![[r#"
        (ast (and (bool true) (bool true) (bool false)))
        ---
    "#]]
    .assert_eq(&dump("true and true and false"));

    expect![[r#"
        (ast (or (bool true) (bool false) (bool true)))
        ---
    "#]]
    .assert_eq(&dump("true or false or true"));

    expect![[r#"
        (ast)
        ---
        error[cannot_mix_and_or]: `and` and `or` cannot be mixed
          ╭▸ :1:15
          │
        1 │ true or false and true
          │      ┬─       ━━━
          │      │        │
          │      │        `and` written here
          │      `or` written here
          │
          ├ note: in most languages, this is permitted; however, it is unclear whether you want `and` or `or` to bind tighter
          ╰ help: wrap one in parentheses, such as (a or b) and c
    "#]]
    .assert_eq(&dump("true or false and true"));

    expect![[r#"
        (ast)
        ---
        error[cannot_mix_and_or]: `and` and `or` cannot be mixed
          ╭▸ :1:16
          │
        1 │ true and false or true
          │      ┬──       ━━
          │      │         │
          │      │         `or` written here
          │      `and` written here
          │
          ├ note: in most languages, this is permitted; however, it is unclear whether you want `and` or `or` to bind tighter
          ╰ help: wrap one in parentheses, such as (a or b) and c
    "#]]
    .assert_eq(&dump("true and false or true"));
}

#[test]
fn not() {
    expect![[r#"
        (ast (not (bool false)))
        ---
    "#]]
    .assert_eq(&dump("not false"));

    expect![[r#"
        (ast (and (not (bool true)) (bool false)))
        ---
    "#]]
    .assert_eq(&dump("not true and false"));

    expect![[r#"
        (ast)
        ---
        error[cannot_have_two_nots]: `not` is applied twice
          ╭▸ :1:1
          │
        1 │ not not true
          │ ┬──━┬──
          │ │   │
          │ │   second `not` written here
          │ first `not` written here
          │
          ├ note: in some languages, this is permitted; however, it is redundant and hard to reason about
          ╰ help: remove the two redundant `not` keywords, leaving just the expression
    "#]]
    .assert_eq(&dump("not not true"));

    expect![[r#"
        (ast)
        ---
        error[cannot_have_two_nots]: `not` is applied twice
          ╭▸ :1:1
          │
        1 │ not not not true
          │ ┬──━┬──
          │ │   │
          │ │   second `not` written here
          │ first `not` written here
          │
          ├ note: in some languages, this is permitted; however, it is redundant and hard to reason about
          ╰ help: remove the two redundant `not` keywords, leaving just the expression
    "#]]
    .assert_eq(&dump("not not not true"));
}

#[test]
fn precedence() {
    expect![[r#"
        (ast (assign (ident i) = (!= (>= (== (> (- (+ (integer 3) (% (* (integer 4) (integer 5)) (integer 6))) (/ (/ (integer 8) (integer 2)) (integer 2))) (- (- (integer 10) (integer 4)) (integer 3))) (integer 7)) (* (integer 2) (integer 3))) (integer 5))))
        ---
    "#]]
    .assert_eq(&dump(
        "i = 3 + 4 * 5 % 6 - 8 / 2 / 2 > 10 - 4 - 3 == 7 >= 2 * 3 != 5",
    ));
}

#[test]
fn negation() {
    expect![[r#"
        (ast (negate (integer 1)))
        ---
    "#]]
    .assert_eq(&dump("-1"));

    expect![[r#"
        (ast)
        ---
        error[cannot_negate_twice]: the negation operator (`-`) is applied twice
          ╭▸ :1:1
          │
        1 │ --1
          │ ┬┬
          │ ││
          │ │second negation written here
          │ first negation written here
          │
          ├ note: in some languages, this is permitted; however, it is redundant and hard to reason about
          ╰ help: remove the two redundant negation operators, leaving just the expression
    "#]]
    .assert_eq(&dump("--1"));

    expect![[r#"
        (ast)
        ---
        error[cannot_negate_twice]: the negation operator (`-`) is applied twice
          ╭▸ :1:1
          │
        1 │ ---1
          │ ┬┬
          │ ││
          │ │second negation written here
          │ first negation written here
          │
          ├ note: in some languages, this is permitted; however, it is redundant and hard to reason about
          ╰ help: remove the two redundant negation operators, leaving just the expression
    "#]]
    .assert_eq(&dump("---1"));
}

#[test]
fn power() {
    expect![[r#"
        (ast (** (integer 2) (integer 3)))
        ---
    "#]]
    .assert_eq(&dump("2 ** 3"));

    expect![[r#"
        (ast (** (integer 2) (integer 3) (integer 4)))
        ---
    "#]]
    .assert_eq(&dump("2 **3** 4"));

    expect![[r#"
        (ast)
        ---
        error[cannot_negate_inside_exponentiation]: negation inside exponentiation is not allowed without parentheses
          ╭▸ :1:1
          │
        1 │ -2 ** 3
          │ ┬━ ── exponentiation operator used here
          │ │
          │ negation used here
          │
          ├ note: in most languages, this is permitted; however, it is unclear whether you want exponentiation or negation to bind tighter
          ╰ help: wrap it in parentheses, such as -(a ** b), (-a) ** b, or a ** (-b)
    "#]]
    .assert_eq(&dump("-2 ** 3"));

    expect![[r#"
        (ast (** (negate (integer 2)) (integer 3)))
        ---
    "#]]
    .assert_eq(&dump("(-2) ** 3"));

    expect![[r#"
        (ast)
        ---
        error[cannot_negate_inside_exponentiation]: negation inside exponentiation is not allowed without parentheses
          ╭▸ :1:1
          │
        1 │ 2 ** -3
          │ ━━┬─ ─ negation used here
          │   │
          │   exponentiation operator used here
          │
          ├ note: in most languages, this is permitted; however, it is unclear whether you want exponentiation or negation to bind tighter
          ╰ help: wrap it in parentheses, such as -(a ** b), (-a) ** b, or a ** (-b)
    "#]]
    .assert_eq(&dump("2 ** -3"));

    expect![[r#"
        (ast (** (integer 2) (negate (integer 3))))
        ---
    "#]]
    .assert_eq(&dump("2 ** (-3)"));
}

#[test]
fn call() {
    expect![[r#"
        (ast (call (ident void) ()))
        ---
    "#]]
    .assert_eq(&dump("void()"));

    expect![[r#"
        (ast (call (ident add) ((integer 1), (integer 2))))
        ---
    "#]]
    .assert_eq(&dump("add(1, 2)"));

    expect![[r#"
        (ast (call (ident curry) ((string "test")) ((integer 2))))
        ---
    "#]]
    .assert_eq(&dump(r#"(curry)("test")(2)"#));

    expect![[r#"
        (ast (call (ident a) ((ident b))))
        ---
    "#]]
    .assert_eq(&dump(indoc! {"
        a
        (b)
    "}));

    expect![[r#"
        (ast (assign (ident x) = (call (integer 1) ((integer 2)))))
        ---
    "#]]
    .assert_eq(&dump(indoc! {"
        x = 1
        (2)
    "}));
}
