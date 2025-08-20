// debug_api.rs - WebAssembly debug interface for the GameBoy emulator
use macboy_core::{cartridge::MBC3, cpu::CPU, gpu::VRAM, mmu::MMU};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

// Import console.log for debugging
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

macro_rules! console_log {
    ($($t:tt)*) => (unsafe { log(&format_args!($($t)*).to_string()) })
}

/// Register state that can be serialized to JavaScript
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RegisterState {
    pub a: u8,
    pub b: u8,
    pub c: u8,
    pub d: u8,
    pub e: u8,
    pub h: u8,
    pub l: u8,
    pub pc: u16,
    pub sp: u16,
    pub flags: FlagState,
    pub ticks: u64,
}

/// CPU flag state
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FlagState {
    pub zero: bool,
    pub negative: bool,
    pub half_carry: bool,
    pub carry: bool,
}

/// Disassembled instruction information
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DisassembledInstruction {
    pub address: u16,
    pub opcode: u8,
    pub mnemonic: String,
    pub operands: String,
    pub bytes: Vec<u8>,
    pub cycles: u8,
}

/// Memory region data
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MemoryRegion {
    pub start_address: u16,
    pub data: Vec<u8>,
}

/// Result of executing an instruction
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ExecutionResult {
    pub cycles: u64,
    pub hit_breakpoint: bool,
    pub pc_before: u16,
    pub pc_after: u16,
}

/// Main GameBoy debugger interface exposed to WebAssembly
#[wasm_bindgen]
pub struct GameBoyDebugger {
    cpu: CPU<'static>,
    breakpoints: std::collections::HashSet<u16>,
    is_running: bool,
}

#[wasm_bindgen]
impl GameBoyDebugger {
    /// Create a new GameBoy debugger instance
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<GameBoyDebugger, JsValue> {
        console_log!("Creating new GameBoy debugger instance...");

        // Create VRAM and MMU
        let vram = Box::leak(Box::new(VRAM::new()));
        let rom_banks = Box::new([(); 0x80].map(|_| Box::new([0u8; 0x4000])));
        let mbc3 = MBC3::new(rom_banks);
        let mmu = MMU::new(vram, Box::new(mbc3));
        let cpu = CPU::new(Box::leak(Box::new(mmu)));

        console_log!("GameBoy debugger instance created successfully!");

        Ok(GameBoyDebugger {
            cpu,
            breakpoints: std::collections::HashSet::new(),
            is_running: false,
        })
    }

    /// Execute one CPU instruction and return the result
    #[wasm_bindgen]
    pub fn step(&mut self) -> Result<JsValue, JsValue> {
        let pc_before = self.cpu.registers.pc;
        console_log!("Stepping instruction at PC: {:04X}", pc_before);

        // Execute one instruction
        let cycles = self.cpu.exec_next_instruction();

        // Check for breakpoints
        let hit_breakpoint = self.breakpoints.contains(&self.cpu.registers.pc);
        if hit_breakpoint {
            self.is_running = false;
            console_log!("Hit breakpoint at PC: {:04X}", self.cpu.registers.pc);
        }

        // Return execution result
        let result = ExecutionResult {
            cycles,
            hit_breakpoint,
            pc_before,
            pc_after: self.cpu.registers.pc,
        };

        serde_wasm_bindgen::to_value(&result).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    /// Pause execution
    #[wasm_bindgen]
    pub fn pause(&mut self) {
        console_log!("Pausing execution");
        self.is_running = false;
    }

    /// Reset the CPU to initial state
    #[wasm_bindgen]
    pub fn reset(&mut self) -> Result<(), JsValue> {
        console_log!("Resetting CPU state");
        // Reset CPU state manually since Default isn't implemented
        self.cpu.registers.a = 0;
        self.cpu.registers.b = 0;
        self.cpu.registers.c = 0;
        self.cpu.registers.d = 0;
        self.cpu.registers.e = 0;
        self.cpu.registers.h = 0;
        self.cpu.registers.l = 0;
        self.cpu.registers.pc = 0;
        self.cpu.registers.sp = 0xFFFE;
        self.cpu.registers.f = 0;
        self.cpu.ticks = 0;
        self.is_running = false;
        Ok(())
    }

    /// Get current CPU register state
    #[wasm_bindgen]
    pub fn get_registers(&self) -> Result<JsValue, JsValue> {
        let state = RegisterState {
            a: self.cpu.registers.a,
            b: self.cpu.registers.b,
            c: self.cpu.registers.c,
            d: self.cpu.registers.d,
            e: self.cpu.registers.e,
            h: self.cpu.registers.h,
            l: self.cpu.registers.l,
            pc: self.cpu.registers.pc,
            sp: self.cpu.registers.sp,
            flags: FlagState {
                zero: self.cpu.registers.get_zero(),
                negative: self.cpu.registers.get_negative(),
                half_carry: self.cpu.registers.get_half_carry(),
                carry: self.cpu.registers.get_carry(),
            },
            ticks: self.cpu.ticks,
        };

        serde_wasm_bindgen::to_value(&state).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    /// Set a register value
    #[wasm_bindgen]
    pub fn set_register(&mut self, register: &str, value: u16) -> Result<(), JsValue> {
        console_log!("Setting register {} to {:04X}", register, value);
        match register.to_lowercase().as_str() {
            "a" => self.cpu.registers.a = value as u8,
            "b" => self.cpu.registers.b = value as u8,
            "c" => self.cpu.registers.c = value as u8,
            "d" => self.cpu.registers.d = value as u8,
            "e" => self.cpu.registers.e = value as u8,
            "h" => self.cpu.registers.h = value as u8,
            "l" => self.cpu.registers.l = value as u8,
            "pc" => self.cpu.registers.pc = value,
            "sp" => self.cpu.registers.sp = value,
            _ => {
                return Err(JsValue::from_str(&format!(
                    "Unknown register: {}",
                    register
                )))
            }
        }
        Ok(())
    }

    /// Read a block of memory
    #[wasm_bindgen]
    pub fn get_memory(&self, start: u16, length: u16) -> Result<JsValue, JsValue> {
        let mut data = Vec::with_capacity(length as usize);

        for addr in start..start.saturating_add(length) {
            data.push(self.cpu.mmu.read(addr));
        }

        let region = MemoryRegion {
            start_address: start,
            data,
        };

        serde_wasm_bindgen::to_value(&region).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    /// Write a byte to memory
    #[wasm_bindgen]
    pub fn set_memory(&mut self, address: u16, value: u8) -> Result<(), JsValue> {
        console_log!("Writing {:02X} to memory address {:04X}", value, address);
        self.cpu.mmu.write(address, value);
        Ok(())
    }

    /// Disassemble instructions starting from an address
    #[wasm_bindgen]
    pub fn disassemble(
        &self,
        start_address: u16,
        instruction_count: u8,
    ) -> Result<JsValue, JsValue> {
        let mut instructions = Vec::new();
        let mut current_address = start_address;

        for _ in 0..instruction_count {
            let opcode = self.cpu.mmu.read(current_address);
            let instruction = self.decode_instruction(current_address, opcode);
            current_address += instruction.bytes.len() as u16;
            instructions.push(instruction);
        }

        serde_wasm_bindgen::to_value(&instructions).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    /// Add a breakpoint at the specified address
    #[wasm_bindgen]
    pub fn add_breakpoint(&mut self, address: u16) -> bool {
        console_log!("Adding breakpoint at {:04X}", address);
        self.breakpoints.insert(address)
    }

    /// Remove a breakpoint at the specified address
    #[wasm_bindgen]
    pub fn remove_breakpoint(&mut self, address: u16) -> bool {
        console_log!("Removing breakpoint at {:04X}", address);
        self.breakpoints.remove(&address)
    }

    /// Clear all breakpoints
    #[wasm_bindgen]
    pub fn clear_breakpoints(&mut self) {
        console_log!("Clearing all breakpoints");
        self.breakpoints.clear();
    }

    /// Get all active breakpoints
    #[wasm_bindgen]
    pub fn get_breakpoints(&self) -> Vec<u16> {
        self.breakpoints.iter().copied().collect()
    }

    /// Load simple test program for demonstration
    #[wasm_bindgen]
    pub fn load_test_program(&mut self) -> Result<(), JsValue> {
        console_log!("Loading test program");

        // Simple test program: Load 0x42 into A, then halt
        let test_program = vec![
            0x3E, 0x42, // LD A, 0x42
            0x06, 0x10, // LD B, 0x10
            0x80, // ADD A, B  (A = 0x42 + 0x10 = 0x52)
            0x00, // NOP
            0x76, // HALT
        ];

        // Load program at 0x0100 (typical Game Boy start address)
        for (i, &byte) in test_program.iter().enumerate() {
            self.cpu.mmu.write(0x0100 + i as u16, byte);
        }

        // Set PC to start of program
        self.cpu.registers.pc = 0x0100;

        console_log!("Test program loaded at 0x0100");
        Ok(())
    }

    /// Get the current instruction at PC
    #[wasm_bindgen]
    pub fn get_current_instruction(&self) -> Result<JsValue, JsValue> {
        let pc = self.cpu.registers.pc;
        let opcode = self.cpu.mmu.read(pc);
        let instruction = self.decode_instruction(pc, opcode);

        serde_wasm_bindgen::to_value(&instruction).map_err(|e| JsValue::from_str(&e.to_string()))
    }
}

// Helper implementations
impl GameBoyDebugger {
    /// Decode an instruction for disassembly
    fn decode_instruction(&self, address: u16, opcode: u8) -> DisassembledInstruction {
        // Basic instruction decoding - this would be expanded with your full opcode set
        let (mnemonic, operands, byte_length, cycles) = match opcode {
            0x00 => ("NOP".to_string(), "".to_string(), 1, 4),
            0x06 => {
                let n = self.cpu.mmu.read(address + 1);
                ("LD".to_string(), format!("B, ${:02X}", n), 2, 8)
            }
            0x3E => {
                let n = self.cpu.mmu.read(address + 1);
                ("LD".to_string(), format!("A, ${:02X}", n), 2, 8)
            }
            0x76 => ("HALT".to_string(), "".to_string(), 1, 4),
            0x77 => ("LD".to_string(), "(HL), A".to_string(), 1, 8),
            0x7E => ("LD".to_string(), "A, (HL)".to_string(), 1, 8),
            0x80 => ("ADD".to_string(), "A, B".to_string(), 1, 4),
            0xC3 => {
                let low = self.cpu.mmu.read(address + 1);
                let high = self.cpu.mmu.read(address + 2);
                let nn = ((high as u16) << 8) | (low as u16);
                ("JP".to_string(), format!("${:04X}", nn), 3, 16)
            }
            0xFE => {
                let n = self.cpu.mmu.read(address + 1);
                ("CP".to_string(), format!("${:02X}", n), 2, 8)
            }
            _ => ("UNKNOWN".to_string(), format!("${:02X}", opcode), 1, 4),
        };

        let mut bytes = vec![opcode];
        for i in 1..byte_length {
            bytes.push(self.cpu.mmu.read(address + i as u16));
        }

        DisassembledInstruction {
            address,
            opcode,
            mnemonic,
            operands,
            bytes,
            cycles,
        }
    }
}
