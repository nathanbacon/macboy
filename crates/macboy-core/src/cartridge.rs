#![allow(dead_code)]

// Re-export MBC traits and types
pub use crate::mbc::{MBC, ReadableMemory, WritableMemory};

pub struct Catridge<T: MBC> {
    mbc: T,
}

impl<T: MBC> Catridge<T> {
    pub fn new(mbc: T) -> Catridge<T> {
        Catridge { mbc }
    }
}
