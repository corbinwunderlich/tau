use core::fmt;

use crate::ast::Dump;
pub use crate::ast::op::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unary {
    Not,
    Neg,
}

impl fmt::Display for Dump<'_, Unary> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.node {
            Unary::Not => "not",
            Unary::Neg => "negate",
        })
    }
}
