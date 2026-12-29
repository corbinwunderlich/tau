#![allow(clippy::too_many_lines)]

mod common;

use annotate_snippets::{Renderer, renderer::DecorStyle};
use expect_test::expect;
use indoc::indoc;
use tau::{ast::Dump, diagnostics::renderer::AnnotateSnippetsRenderer};

use crate::common::analyze;

fn dump<'src>(text: impl Into<&'src str>) -> String {
    let (_, program, pool, map, diagnostics) = analyze(text);
    format!(
        "{}\n---\n{}",
        Dump::new(&program, &pool),
        diagnostics
            .render(
                map,
                &pool,
                &AnnotateSnippetsRenderer::new(&Renderer::plain().decor_style(DecorStyle::Ascii))
            )
            .into_iter()
            .map(|render| format!("{render}\n"))
            .collect::<Box<str>>()
    )
}

#[test]
fn globals() {
    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block)) entry (function 0))
        ---
        error[unexpected_token]: expected `=`, found the end of the file
         --> :1:10
          |
        1 | var i Int
          |          ^
    "#]]
    .assert_eq(&dump("var i Int"));

    expect![[r#"
        (program (global:Int i) (function $entrypoint (sig () -> Unit) (block (assign (global 0) = (integer 1)))) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump("var i Int = 1"));

    expect![[r#"
        (program (global:Int i) (function $entrypoint (sig () -> Unit) (block (assign (global 0) = (integer 1)) (assign (global 0) = (integer 2)))) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump("var i Int = 1; i = 2"));

    expect![[r#"
        (program (global:Int i) (function $entrypoint (sig () -> Unit) (block (assign (global 0) = (integer 1)) (block (assign (global 0) = (integer 2))):Unit)) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump("var i Int = 1; { i = 2 }"));

    expect![[r#"
        (program (global:Int i) (global:Int i) (function $entrypoint (sig () -> Unit) (block (assign (global 0) = (integer 1)) (assign (global 1) = (integer 2)))) entry (function 0))
        ---
        error[cannot_shadow_in_same_scope]: variable `i` is declared more than once in this scope
         --> :1:20
          |
        1 | var i Int = 1; var i Int = 2
          |                    ^
          |
          = note: variables cannot be shadowed in the same scope
    "#]]
    .assert_eq(&dump("var i Int = 1; var i Int = 2"));

    expect![[r#"
        (program (global:Int i) (function $entrypoint (sig () -> Unit) (block (assign (global 0) = (error)))) entry (function 0))
        ---
        error[undeclared_variable]: variable `i` has not been declared
         --> :1:13
          |
        1 | var i Int = i
          |             ^
    "#]]
    .assert_eq(&dump("var i Int = i"));

    expect![[r#"
        (program (global:Int i) (function f (sig () -> Unit) (block (assign (global 0) = (+ (global 0) (integer 1))))) (function $entrypoint (sig () -> Unit) (block (assign (global 0) = (integer 1)))) entry (function 1))
        ---
    "#]]
    .assert_eq(&dump("var i Int = 1; func f() { i = i + 1 }"));
}

#[test]
fn shadowing() {
    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (local:Int i) (local:Int i) (block (block (var (local 0) = (integer 0):Int) (block (var (local 1) = (integer 1):Int)):Unit):Unit)) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump("{ var i Int = 0; { var i Int = 1 ; } }"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (local:Int i) (local:Int i) (block (block (var (local 0) = (integer 0):Int) (block (var (local 1) = (+ (local 0) (integer 1)):Int)):Unit):Unit)) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump("{ var i Int = 0; { var i Int = i + 1; } }"));

    expect![[r#"
        (program (function f (sig (Int,) -> Unit) (local:Int a) (local:Int a) (block (var (local 1) = (+ (local 0) (integer 1)):Int))) (function $entrypoint (sig () -> Unit) (block)) entry (function 1))
        ---
    "#]]
    .assert_eq(&dump(indoc! {"
        func f(a Int) {
            var a Int = a + 1;
        }
    "}));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (local:Int i) (local:Int i) (block (block (var (local 0) = (integer 0):Int) (var (local 0) = (integer 0):Int)):Unit)) entry (function 0))
        ---
        error[cannot_shadow_in_same_scope]: variable `i` is declared more than once in this scope
         --> :1:22
          |
        1 | { var i Int = 0; var i Int = 0 }
          |                      ^
          |
          = note: variables cannot be shadowed in the same scope
    "#]]
    .assert_eq(&dump("{ var i Int = 0; var i Int = 0 }"));

    expect![[r#"
        (program (function f (sig (Int,) -> Unit) (local:Int a) (block)) (function f (sig (Int,) -> Unit) (local:Int b) (block)) (function $entrypoint (sig () -> Unit) (block)) entry (function 2))
        ---
        error[duplicate_function_name]: function `f` is declared more than once
         --> :1:23
          |
        1 | func f(a Int) {} func f(b Int) {}
          |                       ^
    "#]]
    .assert_eq(&dump("func f(a Int) {} func f(b Int) {}"));
}

#[test]
fn scoping() {
    expect![[r#"
        (program (function f (sig (Int,) -> Unit) (local:Int a) (block)) (function $entrypoint (sig () -> Unit) (local:Int i) (block (block (var (local 0) = (integer 0):Int)):Unit (call (function 0) ((error):Int)):Unit)) entry (function 1))
        ---
        error[undeclared_variable]: variable `i` has not been declared
         --> :1:40
          |
        1 | func f(a Int) {}; { var i Int = 0 }; f(i)
          |                                        ^
    "#]]
    .assert_eq(&dump("func f(a Int) {}; { var i Int = 0 }; f(i)"));
}

#[test]
fn type_resolution() {
    expect![[r#"
        (program (global:Int i) (function $entrypoint (sig () -> Unit) (block (assign (global 0) = (integer 0)))) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump("var i Int = 0"));

    expect![[r#"
        (program (global:Int i) (function $entrypoint (sig () -> Unit) (block (assign (global 0) = (bool false)))) entry (function 0))
        ---
        error[unexpected_type]: expected type Int, found Bool
         --> :1:13
          |
        1 | var i Int = false
          |             ^^^^^
    "#]]
    .assert_eq(&dump("var i Int = false"));

    expect![[r#"
        (program (global:Bool b) (function $entrypoint (sig () -> Unit) (block (assign (global 0) = (bool false)))) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump("var b Bool = false"));

    expect![[r#"
        (program (global:Bool b) (function $entrypoint (sig () -> Unit) (block (assign (global 0) = (integer 0)))) entry (function 0))
        ---
        error[unexpected_type]: expected type Bool, found Int
         --> :1:14
          |
        1 | var b Bool = 0
          |              ^
    "#]]
    .assert_eq(&dump("var b Bool = 0"));

    expect![[r#"
        (program (global:Str s) (function $entrypoint (sig () -> Unit) (block (assign (global 0) = (string "string")))) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump(r#"var s Str = "string""#));

    expect![[r#"
        (program (global:Str s) (function $entrypoint (sig () -> Unit) (block (assign (global 0) = (integer 1)))) entry (function 0))
        ---
        error[unexpected_type]: expected type Str, found Int
         --> :1:13
          |
        1 | var s Str = 1
          |             ^
    "#]]
    .assert_eq(&dump("var s Str = 1"));

    expect![[r#"
        (program (global:{Error} u) (function $entrypoint (sig () -> Unit) (block (assign (global 0) = (integer 0)))) entry (function 0))
        ---
        error[unknown_type]: unknown type `Unit`
         --> :1:7
          |
        1 | var u Unit = 0
          |       ^^^^
    "#]]
    .assert_eq(&dump("var u Unit = 0"));

    expect![[r#"
        (program (global:{Error} n) (function $entrypoint (sig () -> Unit) (block (assign (global 0) = (integer 0)))) entry (function 0))
        ---
        error[unknown_type]: unknown type `Never`
         --> :1:7
          |
        1 | var n Never = 0
          |       ^^^^^
    "#]]
    .assert_eq(&dump("var n Never = 0"));
}

#[test]
fn functions() {
    expect![[r#"
        (program (function f (sig (Int,) -> Int) (local:Int a) (block (return (+ (local 0) (integer 1)):Int))) (function $entrypoint (sig () -> Unit) (block)) entry (function 1))
        ---
    "#]]
    .assert_eq(&dump("func f(a Int) Int { return a + 1 }"));

    expect![[r#"
        (program (function f (sig () -> Int) (block (return (bool true):Bool))) (function $entrypoint (sig () -> Unit) (block)) entry (function 1))
        ---
        error[unexpected_type]: expected type Int, found Bool
         --> :1:16
          |
        1 | func f() Int { return true }
          |                ^^^^^^^^^^^
    "#]]
    .assert_eq(&dump("func f() Int { return true }"));

    expect![[r#"
        (program (function f (sig () -> Int) (block (bool true):Bool)) (function $entrypoint (sig () -> Unit) (block)) entry (function 1))
        ---
        error[unexpected_type]: expected type Int, found Bool
         --> :1:14
          |
        1 | func f() Int { true }
          |              ^^^^^^^^
    "#]]
    .assert_eq(&dump("func f() Int { true }"));

    expect![[r#"
        (program (function f (sig () -> Int) (block (return))) (function $entrypoint (sig () -> Unit) (block)) entry (function 1))
        ---
        error[unexpected_type]: expected type Int, found Unit
         --> :1:16
          |
        1 | func f() Int { return }
          |                ^^^^^^
    "#]]
    .assert_eq(&dump("func f() Int { return }"));

    expect![[r#"
        (program (function a (sig () -> Int) (block (integer 1):Int)) (function f (sig () -> Unit) (block (call (function 0) ()):Int)) (function $entrypoint (sig () -> Unit) (block)) entry (function 2))
        ---
    "#]]
    .assert_eq(&dump(indoc! {"
        func a() Int { 1 }
        func f() { a() }
    "}));
}

#[test]
fn discard() {
    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (if (branch if (bool true) then (block (integer 1):Unit)) else (block)):Unit)) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump(indoc! {"
        if true { discard 1 } else {}
    "}));
}

#[test]
fn assign() {
    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (local:Int i) (block (block (var (local 0) = (integer 0):Int) (assign (local 0) = (integer 1))):Unit)) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump("{ var i Int = 0; i = 1; }"));

    expect![[r#"
        (program (function f (sig () -> Unit) (block)) (function $entrypoint (sig () -> Unit) (block (assign (error) = (integer 2)))) entry (function 1))
        ---
        error[value_is_not_assignable]: values cannot be assigned to type `Fn`
         --> :1:14
          |
        1 | func f() {}; f = 2;
          |              ^
    "#]]
    .assert_eq(&dump("func f() {}; f = 2;"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (assign (error) = (integer 2)))) entry (function 0))
        ---
        error[invalid_assignment]: invalid assignment
         --> :1:1
          |
        1 | 1 = 2
          | ^^^^^
    "#]]
    .assert_eq(&dump("1 = 2"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (assign (error) = (integer 0)))) entry (function 0))
        ---
        error[undeclared_variable]: variable `i` has not been declared
         --> :1:1
          |
        1 | i = 0
          | ^
    "#]]
    .assert_eq(&dump("i = 0"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (local:Int i) (block (block (var (local 0) = (integer 0):Int) (assign (local 0) = (bool true))):Unit)) entry (function 0))
        ---
        error[unexpected_type]: expected type Int, found Bool
         --> :1:22
          |
        1 | { var i Int = 0; i = true }
          |                      ^^^^
    "#]]
    .assert_eq(&dump("{ var i Int = 0; i = true }"));
}

#[test]
fn branching() {
    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (if (branch if (bool true) then (block))):Unit)) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump("if true {}"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (if (branch if (integer 0) then (block))):Unit)) entry (function 0))
        ---
        error[unexpected_type]: expected type Bool, found Int
         --> :1:4
          |
        1 | if 0 {}
          |    ^
    "#]]
    .assert_eq(&dump("if 0 {}"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (if (branch if (bool true) then (block (return)))):Unit)) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump("if true { return }"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (if (branch if (bool true) then (block (integer 0):Int)) else (block (integer 1):Int)):Int)) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump("if true { 0 } else { 1 }"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (if (branch if (bool true) then (block (return))) else (block (return))):Never)) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump("if true { return } else { return }"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (if (branch if (bool true) then (block (integer 1):Int)) else (block (return))):Int)) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump("if true { 1 } else { return }"));

    expect![[r#"
        (program (global:Int i) (function $entrypoint (sig () -> Unit) (block (assign (global 0) = (if (branch if (bool true) then (block (string "1"):Str)) else (block (integer 1):Int))))) entry (function 0))
        ---
        error[unexpected_type]: expected type Str, found Int
         --> :1:34
          |
        1 | var i Int = if true { "1" } else { 1 }
          |                                  ^^^^^
    "#]]
    .assert_eq(&dump(r#"var i Int = if true { "1" } else { 1 }"#));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (if (branch if (bool true) then (block (return))) else (block (integer 1):Int)):Int)) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump(r#"if true { return } else { 1 }"#));

    expect![[r#"
        (program (function f (sig () -> Int) (block (if (branch if (bool true) then (block (return (integer 1):Int))) else (block (integer 2):Int)):Int)) (function $entrypoint (sig () -> Unit) (block)) entry (function 1))
        ---
    "#]]
    .assert_eq(&dump("func f() Int { if true { return 1 } else { 2 } }"));
}

#[test]
fn loops() {
    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (while (bool true) (block)):Unit)) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump("while true {}"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (while (integer 0) (block)):Unit)) entry (function 0))
        ---
        error[unexpected_type]: expected type Bool, found Int
         --> :1:7
          |
        1 | while 0 {}
          |       ^
    "#]]
    .assert_eq(&dump("while 0 {}"));
}

#[test]
fn logical() {
    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (and (bool true) (bool false)):Bool)) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump("true and false"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (and (bool true) (integer 0)):Bool)) entry (function 0))
        ---
        error[unexpected_type]: expected type Bool, found Int
         --> :1:10
          |
        1 | true and 0
          |          ^
    "#]]
    .assert_eq(&dump("true and 0"));
}

#[test]
fn not() {
    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (not (bool true)):Bool)) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump("not true"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (not (integer 0)):Bool)) entry (function 0))
        ---
        error[unexpected_type]: expected type Bool, found Int
         --> :1:5
          |
        1 | not 0
          |     ^
    "#]]
    .assert_eq(&dump("not 0"));
}

#[test]
fn comparison() {
    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (== (integer 1) (integer 2)):Bool)) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump("1 == 2"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (== (bool true) (bool false)):Bool)) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump("true == false"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (== (bool true) (bool false)):Bool)) entry (function 0))
        ---
        error[cannot_use_relational_ops_here]: relational operators such as `<` and `>=` cannot be used here
         --> :1:8
          |
        1 | true < false
          |        ^^^^^
          |
          = note: only equality operators such as `==` and `!=` can be used here
    "#]]
    .assert_eq(&dump("true < false"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (error):Bool)) entry (function 0))
        ---
        error[undeclared_variable]: variable `x` has not been declared
         --> :1:1
          |
        1 | x < 1
          | ^
    "#]]
    .assert_eq(&dump("x < 1"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (== (string "first") (string "second")):Bool)) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump(r#""first" == "second""#));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (== (string "first") (string "second")):Bool)) entry (function 0))
        ---
        error[cannot_use_relational_ops_here]: relational operators such as `<` and `>=` cannot be used here
         --> :1:12
          |
        1 | "first" <= "second"
          |            ^^^^^^^^
          |
          = note: only equality operators such as `==` and `!=` can be used here
    "#]]
    .assert_eq(&dump(r#""first" <= "second""#));

    expect![[r#"
        (program (function f (sig () -> Unit) (block)) (function $entrypoint (sig () -> Unit) (block (error):Bool)) entry (function 1))
        ---
        error[cannot_compare_type]: type `Fn` cannot be compared
         --> :1:14
          |
        1 | func f() {}; f == true
          |              ^
    "#]]
    .assert_eq(&dump("func f() {}; f == true"));

    expect![[r#"
        (program (function f (sig () -> Unit) (block)) (function $entrypoint (sig () -> Unit) (block (error):Bool)) entry (function 1))
        ---
        error[cannot_compare_type]: type `Unit` cannot be compared
         --> :1:14
          |
        1 | func f() {}; f() == f()
          |              ^^^
    "#]]
    .assert_eq(&dump("func f() {}; f() == f()"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (error):Bool)) entry (function 0))
        ---
        error[cannot_compare_type]: type `Never` cannot be compared
         --> :1:2
          |
        1 | (if true { return } else { return }) == (if true { return } else { return })
          |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    "#]]
    .assert_eq(&dump(
        "(if true { return } else { return }) == (if true { return } else { return })",
    ));
}

#[test]
fn sum() {
    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (+ (integer 1) (integer 2)):Int)) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump("1 + 2"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (- (integer 1) (integer 2)):Int)) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump("1 - 2"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (concat (string "first") (string "second")):Str)) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump(r#""first" + "second""#));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (concat (string "first") (string "second")):Str)) entry (function 0))
        ---
        error[strings_cannot_be_subtracted]: strings cannot be subtracted from each other
         --> :1:11
          |
        1 | "first" - "second"
          |           ^^^^^^^^
          |
          = note: strings can only be concatenated (added) together
    "#]]
    .assert_eq(&dump(r#""first" - "second""#));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (+ (integer 0) (bool false)):Int)) entry (function 0))
        ---
        error[unexpected_type]: expected type Int, found Bool
         --> :1:5
          |
        1 | 0 + false
          |     ^^^^^
    "#]]
    .assert_eq(&dump("0 + false"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (error):{Error})) entry (function 0))
        ---
        error[unexpected_type]: expected type Int, found Bool
         --> :1:1
          |
        1 | false + 0
          | ^^^^^
    "#]]
    .assert_eq(&dump("false + 0"));
}

#[test]
fn product() {
    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (* (integer 1) (integer 2)):Int)) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump("1 * 2"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (* (bool true) (bool false)):Int)) entry (function 0))
        ---
        error[unexpected_type]: expected type Int, found Bool
         --> :1:1
          |
        1 | true * false
          | ^^^^
        error[unexpected_type]: expected type Int, found Bool
         --> :1:8
          |
        1 | true * false
          |        ^^^^^
    "#]]
    .assert_eq(&dump("true * false"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (* (bool true) (integer 2)):Int)) entry (function 0))
        ---
        error[unexpected_type]: expected type Int, found Bool
         --> :1:1
          |
        1 | true * 2
          | ^^^^
    "#]]
    .assert_eq(&dump("true * 2"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (* (integer 0) (bool false)):Int)) entry (function 0))
        ---
        error[unexpected_type]: expected type Int, found Bool
         --> :1:5
          |
        1 | 0 * false
          |     ^^^^^
    "#]]
    .assert_eq(&dump("0 * false"));
}

#[test]
fn negation() {
    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (negate (integer 1)):Int)) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump("-1"));

    expect![[r#"
        (program (global:Int i) (function $entrypoint (sig () -> Unit) (block (assign (global 0) = (integer 1)) (negate (global 0)):Int)) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump("var i Int = 1; -i"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (negate (bool true)):Int)) entry (function 0))
        ---
        error[unexpected_type]: expected type Int, found Bool
         --> :1:2
          |
        1 | -true
          |  ^^^^
    "#]]
    .assert_eq(&dump("-true"));
}

#[test]
fn power() {
    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (** (integer 2) (integer 2)):Int)) entry (function 0))
        ---
    "#]]
    .assert_eq(&dump("2 ** 2"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (** (bool true) (integer 1)):Int)) entry (function 0))
        ---
        error[unexpected_type]: expected type Int, found Bool
         --> :1:1
          |
        1 | true ** 1
          | ^^^^
    "#]]
    .assert_eq(&dump("true ** 1"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (** (integer 1) (bool true)):Int)) entry (function 0))
        ---
        error[unexpected_type]: expected type Int, found Bool
         --> :1:6
          |
        1 | 1 ** true
          |      ^^^^
    "#]]
    .assert_eq(&dump("1 ** true"));
}

#[test]
fn call() {
    expect![[r#"
        (program (function f (sig (Int,) -> Unit) (local:Int a) (block)) (function $entrypoint (sig () -> Unit) (block (call (function 0) ((integer 1):Int)):Unit)) entry (function 1))
        ---
    "#]]
    .assert_eq(&dump("func f(a Int) {}; f(1)"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (call (error)):{Error})) entry (function 0))
        ---
        error[undeclared_variable]: variable `f` has not been declared
         --> :1:1
          |
        1 | f(1)
          | ^
    "#]]
    .assert_eq(&dump("f(1)"));

    expect![[r#"
        (program (function $entrypoint (sig () -> Unit) (block (call (integer 1)):{Error})) entry (function 0))
        ---
        error[non_callable_type]: type `Int` is not callable
         --> :1:1
          |
        1 | 1(1)
          | ^
    "#]]
    .assert_eq(&dump("1(1)"));

    expect![[r#"
        (program (function f (sig (Int,Int,) -> Unit) (local:Int a) (local:Int b) (block)) (function $entrypoint (sig () -> Unit) (block (call (function 0) ((integer 1):Int, (integer 2):Int)):Unit)) entry (function 1))
        ---
    "#]]
    .assert_eq(&dump("func f(a Int, b Int) {}; f(1, 2)"));

    expect![[r#"
        (program (function f (sig (Int,) -> Unit) (local:Int a) (block)) (function $entrypoint (sig () -> Unit) (block (call (function 0) ((integer 1):Int)):Unit)) entry (function 1))
        ---
        error[wrong_number_of_args]: expected 1 arguments, found 2 arguments
         --> :1:19
          |
        1 | func f(a Int) {}; f(1, 2)
          |                   ^
    "#]]
    .assert_eq(&dump("func f(a Int) {}; f(1, 2)"));

    expect![[r#"
        (program (function f (sig (Int,) -> Bool) (local:Int a) (block)) (function $entrypoint (sig () -> Unit) (block (call (function 0) ((integer 1):Int)):Bool)) entry (function 1))
        ---
        error[unexpected_type]: expected type Bool, found Unit
         --> :1:20
          |
        1 | func f(a Int) Bool {}; f(1)
          |                    ^^
    "#]]
    .assert_eq(&dump("func f(a Int) Bool {}; f(1)"));

    expect![[r#"
        (program (global:Str s) (function $entrypoint (sig () -> Unit) (block (assign (global 0) = (call (integer 1))))) entry (function 0))
        ---
        error[non_callable_type]: type `Int` is not callable
         --> :1:13
          |
        1 | var s Str = 1(3)
          |             ^
    "#]]
    .assert_eq(&dump("var s Str = 1(3)"));
}
