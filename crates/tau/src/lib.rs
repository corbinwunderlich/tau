#![no_std]

extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

pub mod diagnostics;
pub mod lexer;
pub mod source;
