// lib.rs - WebAssembly library entry point
use wasm_bindgen::prelude::*;

// Import console.log for debugging
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

// Macro for easier console logging
macro_rules! console_log {
    ($($t:tt)*) => (log(&format_args!($($t)*).to_string()))
}

// Use smaller allocator for WebAssembly
#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

// Initialize panic hook for better error messages
#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
    console_log!("MacBoy GameBoy emulator initialized!");
}

// Re-export all modules for both binary and library builds
pub mod cartridge;
pub mod cpu;
pub mod gameboy;
pub mod gpu;
pub mod interrupts;
pub mod joypad;
pub mod mmu;
pub mod opcodes;
pub mod port_mode_registers;
pub mod registers;
pub mod run_loop;
pub mod sprite;
pub mod utility;

// WebAssembly debug API module
pub mod debug_api;

#[cfg(test)]
pub mod cpu_comprehensive_tests;
#[cfg(test)]
pub mod debug_test;
