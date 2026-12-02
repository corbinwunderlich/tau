#![no_std]

extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

extern crate self as tau;

pub mod ast;
pub mod diagnostics;
pub mod lexer;
pub mod parser;
pub mod source;
