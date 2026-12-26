mod common;

use expect_test::expect;
use indoc::indoc;
use tau::ast::Dump;

use crate::common::emit;

fn dump<'src>(text: impl Into<&'src str>) -> String {
    let (program, pool) = emit(text);

    format!("{}", Dump::new(&program, &pool),)
}

#[test]
fn basic() {
    expect![[r#"
        consts:
        	c0 = Int 0
        	c1 = Int 1
        	c2 = Int 0
        	c3 = Int 2

        func f0 min(r0 Int,r1 Int,) Int
        	regs:
        		r2 Int
        		r3 Bool
        	0: r3 = lt.int r0, r1
        	1: jump_if_false r3, @4
        	2: r2 = copy r0
        	3: jump @5
        	4: r2 = copy r1
        	5: return r2

        func f1 $entrypoint() Unit
        	regs:
        		r0 Fn#f0
        		r1 Int
        		r2 Int
        		r3 Fn#f0
        		r4 Int
        		r5 Int
        		r6 Int
        		r7 Int
        		r8 Int
        		r9 Fn#f0
        		r10 Int
        		r11 Int
        		r12 Int
        		r13 Int
        		r14 Int
        		r15 Int
        	0: r0 = load_func f0
        	1: r3 = load_func f0
        	2: r6 = load_const c0
        	3: r4 = copy r6
        	4: r7 = load_const c1
        	5: r5 = copy r7
        	6: r8 = call r3(r4,r5,)
        	7: r1 = copy r8
        	8: r9 = load_func f0
        	9: r12 = load_const c2
        	10: r10 = copy r12
        	11: r13 = load_const c3
        	12: r11 = copy r13
        	13: r14 = call r9(r10,r11,)
        	14: r2 = copy r14
        	15: r15 = call r0(r1,r2,)
        	16: return_unit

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
        consts:
        	c0 = Int 1
        	c1 = Int 0

        globals:
        	 g0: Int

        func f0 inc() Unit
        	regs:
        		r0 Int
        		r1 Int
        		r2 Int
        		r3 Int
        	0: r1 = get_global g0
        	1: r2 = load_const c0
        	2: r0 = add.int r1, r2
        	3: r3 = get_global g0
        	4: r3 = copy r0
        	5: store_global g0, r3
        	6: return_unit

        func f1 run() Unit
        	regs:
        		r0 Fn#f0
        		r1 Unit
        	0: r0 = load_func f0
        	1: r1 = call r0()
        	2: return_unit

        func f2 $entrypoint() Unit
        	regs:
        		r0 Int
        		r1 Int
        		r2 Fn#f1
        		r3 Unit
        	0: r0 = load_const c1
        	1: r1 = get_global g0
        	2: r1 = copy r0
        	3: store_global g0, r1
        	4: r2 = load_func f1
        	5: r3 = call r2()
        	6: return_unit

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
}

#[test]
fn never() {
    expect![[r#"
        consts:
        	c0 = Int 0
        	c1 = Int 0

        globals:
        	 g0: Int

        func f0 $entrypoint() Unit
        	regs:
        		r0 Int
        		r1 Int
        		r2 Int
        		r3 Unit
        		r4 Int
        	0: r0 = load_const c0
        	1: r1 = get_global g0
        	2: r1 = copy r0
        	3: store_global g0, r1
        	4: r2 = load_const c1
        	5: return r2
        	6: r4 = get_global g0
        	7: r4 = copy r3
        	8: store_global g0, r4
        	9: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        var i Int = 0
        i = { return 0 }
    "}));

    expect![[r#"
        consts:
        	c0 = Int 0

        func f0 f(r0 Int,) Unit
        	regs:
        	0: return_unit

        func f1 $entrypoint() Unit
        	regs:
        		r0 Fn#f0
        		r1 Int
        		r2 Int
        		r3 Unit
        		r4 Unit
        	0: r0 = load_func f0
        	1: r2 = load_const c0
        	2: return r2
        	3: r1 = copy r3
        	4: r4 = call r0(r1,)
        	5: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        func f(i Int) {
            i
        }

        f({ return 0 })
    "}));
}

#[test]
fn associativity() {
    expect![[r#"
        consts:
        	c0 = Int 1
        	c1 = Int 5

        globals:
        	 g0: Int

        func f0 $entrypoint() Unit
        	regs:
        		r0 Int
        		r1 Int
        		r2 Int
        		r3 Int
        		r4 Int
        		r5 Int
        		r6 Int
        	0: r0 = load_const c0
        	1: r1 = get_global g0
        	2: r1 = copy r0
        	3: store_global g0, r1
        	4: r3 = get_global g0
        	5: r4 = load_const c1
        	6: r5 = get_global g0
        	7: r5 = copy r4
        	8: store_global g0, r5
        	9: r6 = get_global g0
        	10: r2 = add.int r3, r6
        	11: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        var i Int = 1

        i + ({ i = 5; i })
    "}));

    expect![[r#"
        consts:
        	c0 = Int 1
        	c1 = Int 2

        func f0 a() Int
        	regs:
        		r0 Int
        	0: r0 = load_const c0
        	1: return r0

        func f1 b() Int
        	regs:
        		r0 Int
        	0: r0 = load_const c1
        	1: return r0

        func f2 $entrypoint() Unit
        	regs:
        		r0 Int
        		r1 Fn#f0
        		r2 Int
        		r3 Fn#f1
        		r4 Int
        	0: r1 = load_func f0
        	1: r2 = call r1()
        	2: r3 = load_func f1
        	3: r4 = call r3()
        	4: r0 = pow.int r2, r4
        	5: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        func a() Int { 1 }
        func b() Int { 2 }

        a() ** b()
    "}));
}
