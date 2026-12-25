use core::fmt;

use crate::ast::Dump;
pub use crate::ast::op::{Comparison as IntComparison, *};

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoolComparison {
    Eq,
    Ne,
}

impl fmt::Display for Dump<'_, BoolComparison> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.node {
            BoolComparison::Eq => "==",
            BoolComparison::Ne => "!=",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrComparison {
    Eq,
    Ne,
}

impl fmt::Display for Dump<'_, StrComparison> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.node {
            StrComparison::Eq => "==",
            StrComparison::Ne => "!=",
        })
    }
}
