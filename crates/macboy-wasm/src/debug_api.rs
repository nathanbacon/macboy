// debug_api.rs - WebAssembly debug interface for the GameBoy emulator
use macboy_core::{
    cartridge::CartridgeHeader,
    cpu::CPU,
    gpu::VRAM,
    mbc::{create_mbc_from_rom, MBC3},
    mmu::MMU,
};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

// Import console.log for debugging (WASM only)
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

// Conditional logging macro - only logs in WASM builds
#[cfg(target_arch = "wasm32")]
macro_rules! console_log {
    ($($t:tt)*) => (log(&format_args!($($t)*).to_string()))
}

#[cfg(not(target_arch = "wasm32"))]
macro_rules! console_log {
    ($($t:tt)*) => {}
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

/// Result of running until breakpoint
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RunResult {
    pub instructions_executed: u32,
    pub cycles_elapsed: u64,
    pub stop_reason: StopReason,
    pub final_pc: u16,
}

/// Reason for stopping execution
#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum StopReason {
    Breakpoint { address: u16 },
    CycleLimit,
    Halt,
    IllegalOpcode { opcode: u8 },
}

/// Main GameBoy debugger interface exposed to WebAssembly
#[wasm_bindgen]
pub struct GameBoyDebugger {
    cpu: CPU,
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
        let vram = VRAM::new();
        let rom_banks = Box::new([(); 0x80].map(|_| Box::new([0u8; 0x4000])));
        let mbc3 = MBC3::new(rom_banks);
        let mmu = MMU::new(vram, Box::new(mbc3));
        let cpu = CPU::new(mmu);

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
        let test_program = [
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

    /// Load a ROM file and initialize the emulator
    #[wasm_bindgen]
    pub fn load_rom(&mut self, rom_data: &[u8]) -> Result<JsValue, JsValue> {
        console_log!("Loading ROM ({} bytes)", rom_data.len());

        // Parse the ROM header
        let header = CartridgeHeader::parse(rom_data)
            .map_err(|e| JsValue::from_str(&format!("Failed to parse ROM header: {}", e)))?;

        console_log!(
            "ROM: {}, MBC: {:?}, ROM size: {} KB",
            header.title,
            header.mbc_type,
            header.rom_size / 1024
        );

        // Create the appropriate MBC
        let mbc = create_mbc_from_rom(rom_data, header.mbc_type.clone())
            .map_err(|e| JsValue::from_str(&format!("Failed to create MBC: {}", e)))?;

        // Replace the MMU's MBC
        let vram = VRAM::new();
        let new_mmu = MMU::new(vram, mbc);
        self.cpu.mmu = new_mmu;

        // Reset CPU to boot state and set PC to entry point
        self.reset()?;
        self.cpu.registers.pc = 0x0100;

        console_log!("ROM loaded successfully, PC set to 0x0100");

        // Return cartridge info to JavaScript
        serde_wasm_bindgen::to_value(&header).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    /// Load custom instructions at a specified address
    #[wasm_bindgen]
    pub fn load_custom_instructions(&mut self, bytes: &[u8], start_address: Option<u16>) {
        let addr = start_address.unwrap_or(0x0100);
        console_log!("Loading {} bytes at {:04X}", bytes.len(), addr);

        for (i, &byte) in bytes.iter().enumerate() {
            let target_addr = addr.wrapping_add(i as u16);
            // Use write_rom for ROM addresses (0x0000-0x7FFF) to allow debugging
            if target_addr < 0x8000 {
                self.cpu.mmu.write_rom(target_addr, byte);
            } else {
                self.cpu.mmu.write(target_addr, byte);
            }
        }

        // Set PC to start of loaded code
        self.cpu.registers.pc = addr;
    }

    /// Parse hex string and load as instructions
    #[wasm_bindgen]
    pub fn load_hex_string(
        &mut self,
        hex: &str,
        start_address: Option<u16>,
    ) -> Result<u16, JsValue> {
        // Split by whitespace and parse each hex byte
        let bytes: Result<Vec<u8>, _> = hex
            .split_whitespace()
            .map(|s| u8::from_str_radix(s, 16))
            .collect();

        let bytes = bytes.map_err(|e| JsValue::from_str(&format!("Invalid hex string: {}", e)))?;

        let count = bytes.len() as u16;
        self.load_custom_instructions(&bytes, start_address);

        Ok(count)
    }

    /// Run until breakpoint hit or instruction limit reached
    #[wasm_bindgen]
    pub fn run_until_breakpoint(&mut self, max_instructions: u32) -> Result<JsValue, JsValue> {
        let mut instructions = 0u32;
        let start_ticks = self.cpu.ticks;

        while instructions < max_instructions {
            let pc = self.cpu.registers.pc;

            // Check breakpoints before execution (skip first iteration)
            if instructions > 0 && self.breakpoints.contains(&pc) {
                let result = RunResult {
                    instructions_executed: instructions,
                    cycles_elapsed: self.cpu.ticks - start_ticks,
                    stop_reason: StopReason::Breakpoint { address: pc },
                    final_pc: pc,
                };
                return serde_wasm_bindgen::to_value(&result)
                    .map_err(|e| JsValue::from_str(&e.to_string()));
            }

            // Execute one instruction
            let opcode = self.cpu.mmu.read(pc);
            self.cpu.exec_next_instruction();
            instructions += 1;

            // Check for HALT (opcode 0x76)
            if opcode == 0x76 {
                let result = RunResult {
                    instructions_executed: instructions,
                    cycles_elapsed: self.cpu.ticks - start_ticks,
                    stop_reason: StopReason::Halt,
                    final_pc: self.cpu.registers.pc,
                };
                return serde_wasm_bindgen::to_value(&result)
                    .map_err(|e| JsValue::from_str(&e.to_string()));
            }
        }

        // Reached instruction limit
        let result = RunResult {
            instructions_executed: instructions,
            cycles_elapsed: self.cpu.ticks - start_ticks,
            stop_reason: StopReason::CycleLimit,
            final_pc: self.cpu.registers.pc,
        };

        serde_wasm_bindgen::to_value(&result).map_err(|e| JsValue::from_str(&e.to_string()))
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

#[cfg(test)]
mod tests {
    use super::*;

    // Helper to create debugger - only works on WASM target
    #[cfg(target_arch = "wasm32")]
    fn create_debugger() -> GameBoyDebugger {
        GameBoyDebugger::new().unwrap()
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn create_debugger() -> GameBoyDebugger {
        use macboy_core::{cartridge::MBC, cpu::CPU, gpu::VRAM, mbc::MBC3, mmu::MMU};
        use std::collections::HashSet;
        
        // Create a minimal ROM for testing
        let mut rom = vec![0; 32768];
        rom[0x0100] = 0x00; // NOP
        rom[0x0134..0x0143].copy_from_slice(b"TEST ROM\0\0\0\0\0\0\0");
        
        let mbc3 = MBC3::from_rom(&rom);
        let gpu = VRAM::new();
        let mmu = MMU::new(gpu, Box::new(mbc3));
        let cpu = CPU::new(mmu);
        
        GameBoyDebugger {
            cpu,
            breakpoints: HashSet::new(),
            is_running: false,
        }
    }

    #[test]
    fn test_load_hex_string_valid() {
        let mut debugger = create_debugger();

        let result = debugger.load_hex_string("3E 42 06 10", Some(0x0100));
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 4); // 4 bytes loaded

        // Verify bytes were written correctly
        assert_eq!(debugger.cpu.mmu.read(0x0100), 0x3E);
        assert_eq!(debugger.cpu.mmu.read(0x0101), 0x42);
        assert_eq!(debugger.cpu.mmu.read(0x0102), 0x06);
        assert_eq!(debugger.cpu.mmu.read(0x0103), 0x10);

        // Verify PC was set
        assert_eq!(debugger.cpu.registers.pc, 0x0100);
    }

    #[test]
    fn test_load_hex_string_invalid() {
        let mut debugger = create_debugger();

        let result = debugger.load_hex_string("ZZ 42", Some(0x0100));
        assert!(result.is_err());
    }

    #[test]
    fn test_load_hex_string_default_address() {
        let mut debugger = create_debugger();

        let result = debugger.load_hex_string("3E 42", None);
        assert!(result.is_ok());
        assert_eq!(debugger.cpu.registers.pc, 0x0100); // Default address
    }

    #[test]
    fn test_load_custom_instructions() {
        let mut debugger = create_debugger();

        let bytes = vec![0x3E, 0x42, 0x06, 0x10];
        debugger.load_custom_instructions(&bytes, Some(0x0200));

        assert_eq!(debugger.cpu.mmu.read(0x0200), 0x3E);
        assert_eq!(debugger.cpu.mmu.read(0x0201), 0x42);
        assert_eq!(debugger.cpu.registers.pc, 0x0200);
    }

    #[test]
    #[cfg(target_arch = "wasm32")]
    fn test_run_until_breakpoint_hits_breakpoint() {
        let mut debugger = create_debugger();

        // Load simple program: NOP, NOP, HALT
        debugger.load_hex_string("00 00 76", Some(0x0100)).unwrap();

        // Add breakpoint at second NOP
        debugger.add_breakpoint(0x0101);

        let result = debugger.run_until_breakpoint(100).unwrap();
        let result: RunResult = serde_wasm_bindgen::from_value(result).unwrap();

        // Should stop at breakpoint
        match result.stop_reason {
            StopReason::Breakpoint { address } => assert_eq!(address, 0x0101),
            _ => panic!("Expected breakpoint stop reason"),
        }
        assert!(result.instructions_executed > 0);
    }

    #[test]
    #[cfg(target_arch = "wasm32")]
    fn test_run_until_breakpoint_reaches_halt() {
        let mut debugger = create_debugger();

        // Load program: NOP, HALT
        debugger.load_hex_string("00 76", Some(0x0100)).unwrap();

        let result = debugger.run_until_breakpoint(100).unwrap();
        let result: RunResult = serde_wasm_bindgen::from_value(result).unwrap();

        // Should stop at HALT
        match result.stop_reason {
            StopReason::Halt => {}
            _ => panic!("Expected halt stop reason"),
        }
    }

    #[test]
    #[cfg(target_arch = "wasm32")]
    fn test_run_until_breakpoint_reaches_limit() {
        let mut debugger = create_debugger();

        // Load infinite loop: JR -2 (0x18 0xFE)
        debugger.load_hex_string("18 FE", Some(0x0100)).unwrap();

        let result = debugger.run_until_breakpoint(10).unwrap();
        let result: RunResult = serde_wasm_bindgen::from_value(result).unwrap();

        // Should stop at cycle limit
        match result.stop_reason {
            StopReason::CycleLimit => {}
            _ => panic!("Expected cycle limit stop reason"),
        }
        assert_eq!(result.instructions_executed, 10);
    }

    #[test]
    #[cfg(target_arch = "wasm32")]
    fn test_step_execution() {
        let mut debugger = create_debugger();

        // Load NOP instruction
        debugger.load_hex_string("00", Some(0x0100)).unwrap();

        let pc_before = debugger.cpu.registers.pc;
        let result = debugger.step().unwrap();
        let result: ExecutionResult = serde_wasm_bindgen::from_value(result).unwrap();

        assert_eq!(result.pc_before, pc_before);
        assert_eq!(result.pc_after, pc_before + 1); // NOP advances PC by 1
        assert!(result.cycles > 0);
    }

    #[test]
    fn test_breakpoint_management() {
        let mut debugger = create_debugger();

        // Add breakpoints
        assert!(debugger.add_breakpoint(0x0100));
        assert!(debugger.add_breakpoint(0x0200));

        // Adding same breakpoint returns false
        assert!(!debugger.add_breakpoint(0x0100));

        // Get breakpoints
        let breakpoints = debugger.get_breakpoints();
        assert_eq!(breakpoints.len(), 2);
        assert!(breakpoints.contains(&0x0100));
        assert!(breakpoints.contains(&0x0200));

        // Remove breakpoint
        assert!(debugger.remove_breakpoint(0x0100));
        assert!(!debugger.remove_breakpoint(0x0100)); // Already removed

        let breakpoints = debugger.get_breakpoints();
        assert_eq!(breakpoints.len(), 1);

        // Clear all
        debugger.clear_breakpoints();
        assert_eq!(debugger.get_breakpoints().len(), 0);
    }

    #[test]
    #[cfg(target_arch = "wasm32")]
    fn test_register_get_set() {
        let mut debugger = create_debugger();

        // Set register
        debugger.set_register("a", 0x42).unwrap();
        debugger.set_register("pc", 0x1234).unwrap();

        // Get registers
        let regs = debugger.get_registers().unwrap();
        let regs: RegisterState = serde_wasm_bindgen::from_value(regs).unwrap();

        assert_eq!(regs.a, 0x42);
        assert_eq!(regs.pc, 0x1234);
    }

    #[test]
    #[cfg(target_arch = "wasm32")]
    fn test_memory_read_write() {
        let mut debugger = create_debugger();

        // Write memory
        debugger.set_memory(0x8000, 0xAB).unwrap();
        debugger.set_memory(0x8001, 0xCD).unwrap();

        // Read memory
        let mem = debugger.get_memory(0x8000, 4).unwrap();
        let mem: MemoryRegion = serde_wasm_bindgen::from_value(mem).unwrap();

        assert_eq!(mem.start_address, 0x8000);
        assert_eq!(mem.data[0], 0xAB);
        assert_eq!(mem.data[1], 0xCD);
        assert_eq!(mem.data.len(), 4);
    }

    #[test]
    #[ignore] // This test requires wasm-bindgen-test to run in a browser environment
    fn test_load_immediate_and_execute() {
        let mut debugger = GameBoyDebugger::new().unwrap();

        // Load "LD A, $42" instruction at 0x0100
        // Opcode: 0x3E (LD A, n), followed by immediate value 0x42
        debugger.load_hex_string("3E 42", Some(0x0100)).unwrap();

        // Verify A register is initially 0
        let regs_before = debugger.get_registers().unwrap();
        let regs_before: RegisterState = serde_wasm_bindgen::from_value(regs_before).unwrap();
        assert_eq!(regs_before.a, 0);

        // Execute the instruction
        let result = debugger.step().unwrap();
        let result: ExecutionResult = serde_wasm_bindgen::from_value(result).unwrap();

        // Verify execution result
        assert_eq!(result.pc_before, 0x0100);
        assert_eq!(result.pc_after, 0x0102); // LD A, n is 2 bytes
        assert_eq!(result.cycles, 8); // LD A, n takes 8 cycles

        // Verify A register now contains 0x42
        let regs_after = debugger.get_registers().unwrap();
        let regs_after: RegisterState = serde_wasm_bindgen::from_value(regs_after).unwrap();
        assert_eq!(regs_after.a, 0x42);
    }
}
