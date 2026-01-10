// MacBoy Core - GameBoy Emulator Library
// Core emulator logic without external dependencies

#![allow(dead_code)]
#![allow(unused_imports)]
#![allow(unused_variables)]
#![allow(unused_mut)]
#![allow(unused_macros)]

pub mod cartridge;
pub mod cpu;
pub mod gameboy;
pub mod gpu;
pub mod interrupts;
pub mod joypad;
pub mod mbc;
pub mod mmu;
pub mod opcodes;
pub mod platform_time;
pub mod port_mode_registers;
pub mod registers;
pub mod run_loop;
pub mod sprite;

// Test modules
#[cfg(test)]
pub mod cpu_tests;
#[cfg(test)]
pub mod opcode_tests;
#[cfg(test)]
pub mod debug_test;

pub mod utility;

// Re-export common types
pub use cartridge::*;
pub use cpu::*;
pub use gameboy::*;
pub use gpu::*;
pub use interrupts::*;
pub use joypad::*;
pub use mmu::*;
pub use opcodes::*;
pub use registers::*;
pub use sprite::*;
