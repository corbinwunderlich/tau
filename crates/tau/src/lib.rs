#![no_std]

extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

extern crate self as tau;

pub mod analyzer;
pub mod ast;
pub mod bytecode;
pub mod diagnostics;
pub mod emitter;
pub mod hir;
pub mod lexer;
pub mod mem;
pub mod native;
pub mod parser;
pub mod source;
pub mod vm;

#[cfg(not(feature = "std"))]
use hashbrown::HashMap as BaseHashMap;
use rustc_hash::FxBuildHasher;
#[cfg(feature = "std")]
use std::collections::HashMap as BaseHashMap;

pub(crate) type HashMap<K, V> = BaseHashMap<K, V, FxBuildHasher>;
