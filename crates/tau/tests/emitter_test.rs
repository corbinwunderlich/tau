#![allow(clippy::too_many_lines)]

mod common;

use expect_test::expect;
use indoc::indoc;
use tau::ast::Dump;

use crate::common::emit;

fn dump<'src>(text: impl Into<&'src str>) -> String {
    let (program, pool) = emit(text);

    format!("{}", Dump::new(&program, &pool))
}

#[test]
fn var_decl() {
    expect![[r#"
        func f0 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        		r4
        	0: r1 = load_bool false
        	1: r2 = copy r1
        	2: r0 = copy r2
        	3: r2 = load_bool true
        	4: r3 = copy r2
        	5: r0 = copy r3
        	6: r4 = copy r3
        	7: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        {
            var i Bool = false
            i = true
        }
    "}));
}

#[test]
fn branching() {
    expect![[r#"
        globals:
        	 g0: Int

        func f0 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        		r4
        		r5
        		r6
        	0: r0 = load_int 0
        	1: r1 = copy r0
        	2: r2 = copy r1
        	3: store_global g0, r2
        	4: r1 = load_bool true
        	5: r3 = copy r1
        	6: jump_if_false r3, @12
        	7: r3 = load_int 1
        	8: r4 = copy r3
        	9: r5 = copy r4
        	10: store_global g0, r5
        	11: jump @16
        	12: r5 = load_int 2
        	13: r4 = copy r5
        	14: r6 = copy r4
        	15: store_global g0, r6
        	16: r6 = copy r2
        	17: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        var i Int = 0

        if true { i = 1 } else { i = 2 }
    "}));

    expect![[r#"
        globals:
        	 g0: Int

        func f0 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        	0: r1 = load_bool true
        	1: r2 = copy r1
        	2: jump_if_false r2, @5
        	3: return_unit
        	4: jump @6
        	5: return_unit
        	6: r2 = copy r0
        	7: r3 = copy r2
        	8: store_global g0, r3
        	9: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        var i Int = if true { return } else { return }
    "}));
}

#[test]
fn loops() {
    expect![[r#"
        globals:
        	 g0: Int

        func f0 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        		r4
        		r5
        		r6
        		r7
        		r8
        	0: r0 = load_int 0
        	1: r1 = copy r0
        	2: r2 = copy r1
        	3: store_global g0, r2
        	4: r1 = get_global g0
        	5: r3 = copy r1
        	6: r4 = load_int 10
        	7: r5 = copy r4
        	8: r2 = lt.int r3, r5
        	9: r5 = copy r2
        	10: jump_if_false r5, @20
        	11: r3 = get_global g0
        	12: r6 = copy r3
        	13: r7 = load_int 1
        	14: r8 = copy r7
        	15: r5 = add.int r6, r8
        	16: r8 = copy r5
        	17: r6 = copy r8
        	18: store_global g0, r6
        	19: jump @4
        	20: r8 = copy r6
        	21: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        var i Int = 0

        while i < 10 {
            i = i + 1
        }
    "}));
}

#[test]
fn blocks() {
    expect![[r#"
        func f0 f(r0,) Int
        	regs:
        		r1
        		r2
        		r3
        		r4
        	0: r2 = copy r0
        	1: r3 = load_int 1
        	2: r4 = copy r3
        	3: r1 = sub.int r2, r4
        	4: r4 = copy r1
        	5: return r4

        func f1 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        		r4
        		r5
        		r6
        		r7
        		r8
        		r9
        		r10
        		r11
        		r12
        		r13
        		r14
        		r15
        		r16
        		r17
        		r18
        		r19
        		r20
        		r21
        		r22
        	0: r3 = load_int 0
        	1: r4 = copy r3
        	2: r0 = copy r4
        	3: r4 = load_func f0
        	4: r5 = copy r4
        	5: r6 = copy r5
        	6: r8 = copy r0
        	7: r9 = load_int 1
        	8: r10 = copy r9
        	9: r5 = add.int r8, r10
        	10: r10 = copy r5
        	11: r7 = copy r10
        	12: r10 = call r6(r7,)
        	13: r7 = copy r10
        	14: r7 = load_int 1
        	15: r8 = copy r7
        	16: r1 = copy r8
        	17: r8 = load_func f0
        	18: r11 = copy r8
        	19: r12 = copy r11
        	20: r14 = copy r1
        	21: r15 = load_int 1
        	22: r16 = copy r15
        	23: r11 = add.int r14, r16
        	24: r16 = copy r11
        	25: r13 = copy r16
        	26: r16 = call r12(r13,)
        	27: r13 = copy r16
        	28: r14 = copy r13
        	29: r2 = copy r14
        	30: r17 = load_int 1
        	31: r18 = copy r17
        	32: r19 = load_int 1
        	33: r20 = copy r19
        	34: r14 = add.int r18, r20
        	35: r20 = load_int 1
        	36: r18 = copy r20
        	37: r14 = add.int r14, r18
        	38: r18 = load_int 1
        	39: r21 = copy r18
        	40: r14 = add.int r14, r21
        	41: r21 = copy r14
        	42: r22 = copy r21
        	43: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        func f(i Int) Int {
            i - 1
        }

        {
            var i Int = {
                var a Int = 0
                f(a + 1)

                var b Int = 1
                f(b + 1)
            }

            1 + 1 + 1 + 1
        }
    "}));
}

#[test]
fn logical() {
    expect![[r#"
        globals:
        	 g0: Bool
        	 g1: Bool
        	 g2: Bool

        func f0 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        		r4
        		r5
        		r6
        		r7
        	0: r0 = load_bool true
        	1: r1 = copy r0
        	2: r2 = copy r1
        	3: store_global g0, r2
        	4: r2 = load_bool false
        	5: r1 = copy r2
        	6: r3 = copy r1
        	7: store_global g1, r3
        	8: r3 = load_bool true
        	9: r1 = copy r3
        	10: r4 = copy r1
        	11: store_global g2, r4
        	12: r1 = get_global g0
        	13: r5 = copy r1
        	14: r4 = copy r5
        	15: jump_if_false r4, @23
        	16: r5 = get_global g1
        	17: r6 = copy r5
        	18: r4 = copy r6
        	19: jump_if_false r4, @23
        	20: r6 = get_global g2
        	21: r7 = copy r6
        	22: r4 = copy r7
        	23: r7 = copy r4
        	24: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        var a Bool = true
        var b Bool = false
        var c Bool = true

        a and b and c
    "}));

    expect![[r#"
        globals:
        	 g0: Bool
        	 g1: Bool
        	 g2: Bool

        func f0 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        		r4
        		r5
        		r6
        		r7
        	0: r0 = load_bool true
        	1: r1 = copy r0
        	2: r2 = copy r1
        	3: store_global g0, r2
        	4: r2 = load_bool false
        	5: r1 = copy r2
        	6: r3 = copy r1
        	7: store_global g1, r3
        	8: r3 = load_bool true
        	9: r1 = copy r3
        	10: r4 = copy r1
        	11: store_global g2, r4
        	12: r1 = get_global g0
        	13: r5 = copy r1
        	14: r4 = copy r5
        	15: jump_if_true r4, @23
        	16: r5 = get_global g1
        	17: r6 = copy r5
        	18: r4 = copy r6
        	19: jump_if_true r4, @23
        	20: r6 = get_global g2
        	21: r7 = copy r6
        	22: r4 = copy r7
        	23: r7 = copy r4
        	24: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        var a Bool = true
        var b Bool = false
        var c Bool = true

        a or b or c
    "}));
}

#[test]
fn unary() {
    expect![[r#"
        func f0 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        	0: r0 = load_int 1
        	1: r1 = copy r0
        	2: r2 = neg.int r1
        	3: r1 = copy r2
        	4: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        -1
    "}));

    expect![[r#"
        func f0 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        	0: r0 = load_bool true
        	1: r1 = copy r0
        	2: r2 = not.bool r1
        	3: r1 = copy r2
        	4: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        not true
    "}));
}

#[test]
fn comparison() {
    expect![[r#"
        consts:
        	c0 = Str "a"
        	c1 = Str "b"

        globals:
        	 g0: Str
        	 g1: Str
        	 g2: Bool

        func f0 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        		r4
        		r5
        		r6
        	0: r0 = load_const c0
        	1: r1 = copy r0
        	2: r2 = copy r1
        	3: store_global g0, r2
        	4: r2 = load_const c1
        	5: r1 = copy r2
        	6: r3 = copy r1
        	7: store_global g1, r3
        	8: r1 = get_global g0
        	9: r4 = copy r1
        	10: r5 = get_global g1
        	11: r6 = copy r5
        	12: r3 = eq.str r4, r6
        	13: r3 = not.bool r3
        	14: r6 = copy r3
        	15: r4 = copy r6
        	16: store_global g2, r4
        	17: return_unit

    "#]]
    .assert_eq(&dump(indoc! {r#"
        var a Str = "a"
        var b Str = "b"
        var c Bool = a != b
    "#}));

    expect![[r#"
        func f0 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        		r4
        		r5
        	0: r1 = load_int 1
        	1: r2 = copy r1
        	2: r3 = load_int 2
        	3: r4 = copy r3
        	4: r0 = lt.int r2, r4
        	5: jump_if_false r0, @9
        	6: r2 = load_int 3
        	7: r5 = copy r2
        	8: r0 = lt.int r4, r5
        	9: r5 = copy r0
        	10: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        1 < 2 < 3
    "}));

    expect![[r#"
        func f0 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        		r4
        		r5
        	0: r1 = load_int 1
        	1: r2 = copy r1
        	2: r3 = load_int 2
        	3: r4 = copy r3
        	4: r0 = lt.int r4, r2
        	5: jump_if_false r0, @9
        	6: r2 = load_int 2
        	7: r5 = copy r2
        	8: r0 = le.int r5, r4
        	9: r5 = copy r0
        	10: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        1 > 2 >= 2
    "}));

    expect![[r#"
        func f0 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        		r4
        		r5
        	0: r1 = load_int 1
        	1: r2 = copy r1
        	2: r3 = load_int 1
        	3: r4 = copy r3
        	4: r0 = eq.int r2, r4
        	5: jump_if_false r0, @9
        	6: r2 = load_int 2
        	7: r5 = copy r2
        	8: r0 = le.int r4, r5
        	9: r5 = copy r0
        	10: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        1 == 1 <= 2
    "}));

    expect![[r#"
        func f0 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        		r4
        		r5
        	0: r1 = load_int 1
        	1: r2 = copy r1
        	2: r3 = load_int 1
        	3: r4 = copy r3
        	4: r0 = eq.int r2, r4
        	5: jump_if_false r0, @9
        	6: r2 = load_int 2
        	7: r5 = copy r2
        	8: r0 = le.int r4, r5
        	9: r5 = copy r0
        	10: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        1 == 1 <= 2
    "}));

    expect![[r#"
        func f0 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        		r4
        		r5
        	0: r1 = load_bool true
        	1: r2 = copy r1
        	2: r3 = load_bool true
        	3: r4 = copy r3
        	4: r0 = eq.bool r2, r4
        	5: jump_if_false r0, @10
        	6: r2 = load_bool false
        	7: r5 = copy r2
        	8: r0 = eq.bool r4, r5
        	9: r0 = not.bool r0
        	10: r5 = copy r0
        	11: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        true == true != false
    "}));
}

#[test]
fn concatenation() {
    expect![[r#"
        consts:
        	c0 = Str "first"
        	c1 = Str "second"

        func f0 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        		r4
        	0: r1 = load_const c0
        	1: r2 = copy r1
        	2: r3 = load_const c1
        	3: r4 = copy r3
        	4: r0 = concat.str r2, r4
        	5: r4 = load_const c0
        	6: r2 = copy r4
        	7: r0 = concat.str r0, r2
        	8: r2 = copy r0
        	9: return_unit

    "#]]
    .assert_eq(&dump(indoc! {r#"
        "first" + "second" + "first"
    "#}));
}

#[test]
fn product() {
    expect![[r#"
        func f0 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        		r4
        		r5
        	0: r1 = load_int 1
        	1: r2 = copy r1
        	2: r3 = load_int 2
        	3: r4 = copy r3
        	4: r0 = mul.int r2, r4
        	5: r4 = load_int 2
        	6: r2 = copy r4
        	7: r0 = div.int r0, r2
        	8: r2 = load_int 1
        	9: r5 = copy r2
        	10: r0 = mod.int r0, r5
        	11: r5 = copy r0
        	12: return_unit

    "#]]
    .assert_eq(&dump(indoc! {r#"
        1 * 2 / 2 % 1
    "#}));
}

#[test]
fn exponentiation() {
    expect![[r#"
        func f0 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        		r4
        		r5
        		r6
        		r7
        		r8
        	0: r1 = load_int 2
        	1: r2 = copy r1
        	2: r3 = load_int 3
        	3: r4 = copy r3
        	4: r5 = load_int 4
        	5: r6 = copy r5
        	6: r7 = load_int 5
        	7: r8 = copy r7
        	8: r0 = pow.int r6, r8
        	9: r0 = pow.int r4, r0
        	10: r0 = pow.int r2, r0
        	11: r2 = copy r0
        	12: return_unit

    "#]]
    .assert_eq(&dump(indoc! {r#"
        2 ** 3 ** 4 ** 5
    "#}));

    expect![[r#"
        func f0 a() Int
        	regs:
        		r0
        		r1
        	0: r0 = load_int 1
        	1: r1 = copy r0
        	2: return r1

        func f1 b() Int
        	regs:
        		r0
        		r1
        	0: r0 = load_int 2
        	1: r1 = copy r0
        	2: return r1

        func f2 c() Int
        	regs:
        		r0
        		r1
        	0: r0 = load_int 3
        	1: r1 = copy r0
        	2: return r1

        func f3 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        		r4
        		r5
        		r6
        		r7
        		r8
        		r9
        		r10
        		r11
        		r12
        	0: r1 = load_func f0
        	1: r2 = copy r1
        	2: r3 = copy r2
        	3: r2 = call r3()
        	4: r4 = copy r2
        	5: r5 = load_func f1
        	6: r6 = copy r5
        	7: r7 = copy r6
        	8: r6 = call r7()
        	9: r8 = copy r6
        	10: r9 = load_func f2
        	11: r10 = copy r9
        	12: r11 = copy r10
        	13: r10 = call r11()
        	14: r12 = copy r10
        	15: r0 = pow.int r8, r12
        	16: r0 = pow.int r4, r0
        	17: r4 = copy r0
        	18: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        func a() Int { 1 }
        func b() Int { 2 }
        func c() Int { 3 }

        a() ** b() ** c()
    "}));

    expect![[r#"
        globals:
        	 g0: Int

        func f0 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        		r4
        		r5
        		r6
        		r7
        		r8
        		r9
        		r10
        	0: r2 = load_int 2
        	1: r3 = copy r2
        	2: r4 = load_int 1
        	3: r5 = copy r4
        	4: r6 = load_int 2
        	5: r7 = copy r6
        	6: r1 = pow.int r5, r7
        	7: r1 = pow.int r3, r1
        	8: r3 = copy r1
        	9: r7 = load_int 3
        	10: r8 = copy r7
        	11: r9 = load_int 4
        	12: r10 = copy r9
        	13: r5 = add.int r8, r10
        	14: r10 = copy r5
        	15: r0 = add.int r3, r10
        	16: r10 = copy r0
        	17: r3 = copy r10
        	18: store_global g0, r3
        	19: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        var i Int = (2 ** 1 ** 2) + (3 + 4)
    "}));
}

#[test]
fn const_int() {
    expect![[r#"
        consts:
        	c0 = Int 32768

        globals:
        	 g0: Int
        	 g1: Int

        func f0 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        	0: r0 = load_int 1
        	1: r1 = copy r0
        	2: r2 = copy r1
        	3: store_global g0, r2
        	4: r2 = load_const c0
        	5: r1 = copy r2
        	6: r3 = copy r1
        	7: store_global g1, r3
        	8: return_unit

    "#]]
    .assert_eq(&dump(indoc! {r#"
        var a Int = 1
        var b Int = 0x8000
    "#}));
}

#[test]
fn basic() {
    expect![[r#"
        func f0 min(r0,r1,) Int
        	regs:
        		r2
        		r3
        		r4
        		r5
        	0: r4 = copy r0
        	1: r5 = copy r1
        	2: r3 = lt.int r4, r5
        	3: r5 = copy r3
        	4: jump_if_false r5, @8
        	5: r5 = copy r0
        	6: r2 = copy r5
        	7: jump @10
        	8: r5 = copy r1
        	9: r2 = copy r5
        	10: r5 = copy r2
        	11: return r5

        func f1 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        		r4
        		r5
        		r6
        		r7
        		r8
        		r9
        		r10
        		r11
        		r12
        		r13
        		r14
        		r15
        	0: r0 = load_func f0
        	1: r1 = copy r0
        	2: r2 = copy r1
        	3: r1 = load_func f0
        	4: r5 = copy r1
        	5: r6 = copy r5
        	6: r5 = load_int 0
        	7: r9 = copy r5
        	8: r7 = copy r9
        	9: r9 = load_int 1
        	10: r10 = copy r9
        	11: r8 = copy r10
        	12: r10 = call r6(r7,r8,)
        	13: r8 = copy r10
        	14: r3 = copy r8
        	15: r8 = load_func f0
        	16: r7 = copy r8
        	17: r11 = copy r7
        	18: r7 = load_int 0
        	19: r14 = copy r7
        	20: r12 = copy r14
        	21: r14 = load_int 2
        	22: r15 = copy r14
        	23: r13 = copy r15
        	24: r15 = call r11(r12,r13,)
        	25: r13 = copy r15
        	26: r4 = copy r13
        	27: r13 = call r2(r3,r4,)
        	28: r4 = copy r13
        	29: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        func min(a Int, b Int) Int {
            if a < b { a } else { b }
        }

        min(min(0, 1), min(0, 2))
    "}));
}

#[test]
fn unit() {
    expect![[r#"
        globals:
        	 g0: Int

        func f0 inc() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        		r4
        	0: r1 = get_global g0
        	1: r2 = copy r1
        	2: r3 = load_int 1
        	3: r4 = copy r3
        	4: r0 = add.int r2, r4
        	5: r4 = copy r0
        	6: r2 = copy r4
        	7: store_global g0, r2
        	8: return_unit

        func f1 run() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        	0: r0 = load_func f0
        	1: r1 = copy r0
        	2: r2 = copy r1
        	3: r1 = call r2()
        	4: r3 = copy r1
        	5: return_unit

        func f2 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        		r4
        	0: r0 = load_int 0
        	1: r1 = copy r0
        	2: r2 = copy r1
        	3: store_global g0, r2
        	4: r2 = load_func f1
        	5: r1 = copy r2
        	6: r3 = copy r1
        	7: r1 = call r3()
        	8: r4 = copy r1
        	9: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        var i Int = 0

        func inc() {
            i = i + 1
        }

        func run() {
            return inc()
        }

        run()
    "}));

    expect![[r#"
        func f0 a() Int
        	regs:
        		r0
        		r1
        	0: r0 = load_int 1
        	1: r1 = copy r0
        	2: return r1

        func f1 f() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        	0: r0 = load_func f0
        	1: r1 = copy r0
        	2: r2 = copy r1
        	3: r1 = call r2()
        	4: r3 = copy r1
        	5: return_unit

        func f2 $entrypoint() Unit
        	regs:
        	0: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        func a() Int { 1 }
        func f() { a() }
    "}));
}

#[test]
fn never() {
    expect![[r#"
        globals:
        	 g0: Int

        func f0 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        	0: r0 = load_int 0
        	1: r1 = copy r0
        	2: r2 = copy r1
        	3: store_global g0, r2
        	4: return_unit
        	5: r1 = copy r2
        	6: r3 = copy r1
        	7: store_global g0, r3
        	8: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        var i Int = 0
        i = { return }
    "}));
}

#[test]
fn associativity() {
    expect![[r#"
        func f0 $entrypoint() Unit
        	regs:
        		r0
        		r1
        		r2
        		r3
        		r4
        		r5
        		r6
        	0: r1 = load_int 1
        	1: r2 = copy r1
        	2: r0 = copy r2
        	3: r3 = copy r0
        	4: r4 = load_int 5
        	5: r5 = copy r4
        	6: r0 = copy r5
        	7: r5 = copy r0
        	8: r6 = copy r5
        	9: r2 = add.int r3, r6
        	10: r6 = copy r2
        	11: r3 = copy r6
        	12: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        {
            var i Int = 1

            i + ({ i = 5; i })
        }
    "}));
}
