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
        	0: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        func min(a Int, b Int) Int {
            if a < b { a } else { b }
        }
    "}));
}
