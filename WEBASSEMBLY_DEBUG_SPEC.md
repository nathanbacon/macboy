# WebAssembly Debug Terminal - Technical Specification

## 🎯 Project Goals

Create a web-based debugging interface for the MacBoy GameBoy emulator that provides:

- Real-time CPU state visualization
- Interactive memory inspection and editing
- Step-by-step instruction execution
- Breakpoint management
- Disassembly viewer with syntax highlighting

## 🏗️ Architecture Deep Dive

### Core Components

```mermaid
graph TB
    A[React Debug UI] --> B[WebAssembly Bridge]
    B --> C[Rust Emulator Core]

    A --> A1[Register Panel]
    A --> A2[Memory Viewer]
    A --> A3[Disassembly View]
    A --> A4[Control Panel]
    A --> A5[Breakpoint Manager]

    B --> B1[wasm-bindgen Exports]
    B --> B2[State Serialization]
    B --> B3[Error Handling]

    C --> C1[CPU Debug API]
    C --> C2[Memory Inspector]
    C --> C3[Breakpoint Engine]
    C --> C4[Instruction Decoder]
```

### Data Flow

1. **User Action** (React) → **WebAssembly Call** → **Rust Processing** → **State Update**
2. **State Change** (Rust) → **Serialization** → **JavaScript Update** → **UI Render**

## 🔧 Implementation Phases

### Phase 1: WebAssembly Foundation (Week 1-2)

#### 1.1 Cargo Configuration

```toml
# Cargo.toml additions
[lib]
crate-type = ["cdylib"]

[dependencies]
wasm-bindgen = "0.2"
js-sys = "0.3"
web-sys = "0.3"
serde = { version = "1.0", features = ["derive"] }
serde-wasm-bindgen = "0.4"
console_error_panic_hook = "0.1"
wee_alloc = "0.4"

[dependencies.web-sys]
version = "0.3"
features = [
  "console",
  "Performance",
  "Window",
]
```

#### 1.2 Debug API Structure

```rust
// src/debug_api.rs
use wasm_bindgen::prelude::*;
use serde::{Deserialize, Serialize};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

macro_rules! console_log {
    ($($t:tt)*) => (log(&format_args!($($t)*).to_string()))
}

// Global allocator for smaller WASM binary
#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
}

#[derive(Serialize, Deserialize)]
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

#[derive(Serialize, Deserialize)]
pub struct FlagState {
    pub zero: bool,
    pub negative: bool,
    pub half_carry: bool,
    pub carry: bool,
}

#[derive(Serialize, Deserialize)]
pub struct DisassembledInstruction {
    pub address: u16,
    pub opcode: u8,
    pub mnemonic: String,
    pub operands: String,
    pub bytes: Vec<u8>,
    pub cycles: u8,
}

#[derive(Serialize, Deserialize)]
pub struct MemoryRegion {
    pub start_address: u16,
    pub data: Vec<u8>,
}

#[wasm_bindgen]
pub struct GameBoyDebugger {
    cpu: CPU<'static, MBC3>,
    breakpoints: std::collections::HashSet<u16>,
    watch_addresses: std::collections::HashSet<u16>,
    execution_history: Vec<u16>, // Last N PC values
    is_running: bool,
}

#[wasm_bindgen]
impl GameBoyDebugger {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<GameBoyDebugger, JsValue> {
        let vram = Box::leak(Box::new(VRAM::new()));
        let mmu = MMU::new_with_mbc3(vram);
        let cpu = CPU::new(Box::leak(Box::new(mmu)));

        Ok(GameBoyDebugger {
            cpu,
            breakpoints: std::collections::HashSet::new(),
            watch_addresses: std::collections::HashSet::new(),
            execution_history: Vec::with_capacity(1000),
            is_running: false,
        })
    }

    // Execution Control
    #[wasm_bindgen]
    pub fn step(&mut self) -> Result<JsValue, JsValue> {
        let pc_before = self.cpu.registers.pc;

        // Execute one instruction
        let cycles = self.cpu.exec_next_instruction();

        // Record execution history
        self.execution_history.push(pc_before);
        if self.execution_history.len() > 1000 {
            self.execution_history.remove(0);
        }

        // Check for breakpoints
        if self.breakpoints.contains(&self.cpu.registers.pc) {
            self.is_running = false;
        }

        // Return execution result
        let result = serde_wasm_bindgen::to_value(&ExecutionResult {
            cycles,
            hit_breakpoint: self.breakpoints.contains(&self.cpu.registers.pc),
            pc_before,
            pc_after: self.cpu.registers.pc,
        })?;

        Ok(result)
    }

    #[wasm_bindgen]
    pub fn run_until_breakpoint(&mut self) -> Result<JsValue, JsValue> {
        self.is_running = true;
        let mut total_cycles = 0u64;
        let mut instructions_executed = 0u32;

        while self.is_running && instructions_executed < 10000 { // Safety limit
            let cycles = self.cpu.exec_next_instruction();
            total_cycles += cycles;
            instructions_executed += 1;

            // Check breakpoints
            if self.breakpoints.contains(&self.cpu.registers.pc) {
                self.is_running = false;
                break;
            }
        }

        let result = serde_wasm_bindgen::to_value(&RunResult {
            total_cycles,
            instructions_executed,
            stopped_at_breakpoint: !self.is_running,
        })?;

        Ok(result)
    }

    #[wasm_bindgen]
    pub fn pause(&mut self) {
        self.is_running = false;
    }

    #[wasm_bindgen]
    pub fn reset(&mut self) -> Result<(), JsValue> {
        // Reset CPU state
        self.cpu.registers = Default::default();
        self.cpu.ticks = 0;
        self.execution_history.clear();
        self.is_running = false;
        Ok(())
    }

    // State Inspection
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
            sp: self.cpu.registers.get_sp(),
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

    #[wasm_bindgen]
    pub fn set_register(&mut self, register: &str, value: u16) -> Result<(), JsValue> {
        match register.to_lowercase().as_str() {
            "a" => self.cpu.registers.a = value as u8,
            "b" => self.cpu.registers.b = value as u8,
            "c" => self.cpu.registers.c = value as u8,
            "d" => self.cpu.registers.d = value as u8,
            "e" => self.cpu.registers.e = value as u8,
            "h" => self.cpu.registers.h = value as u8,
            "l" => self.cpu.registers.l = value as u8,
            "pc" => self.cpu.registers.pc = value,
            "sp" => self.cpu.registers.set_sp(value),
            _ => return Err(JsValue::from_str(&format!("Unknown register: {}", register))),
        }
        Ok(())
    }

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

    #[wasm_bindgen]
    pub fn set_memory(&mut self, address: u16, value: u8) -> Result<(), JsValue> {
        self.cpu.mmu.write(address, value);
        Ok(())
    }

    #[wasm_bindgen]
    pub fn disassemble(&self, start_address: u16, instruction_count: u8) -> Result<JsValue, JsValue> {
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

    // Breakpoint Management
    #[wasm_bindgen]
    pub fn add_breakpoint(&mut self, address: u16) -> bool {
        self.breakpoints.insert(address)
    }

    #[wasm_bindgen]
    pub fn remove_breakpoint(&mut self, address: u16) -> bool {
        self.breakpoints.remove(&address)
    }

    #[wasm_bindgen]
    pub fn clear_breakpoints(&mut self) {
        self.breakpoints.clear();
    }

    #[wasm_bindgen]
    pub fn get_breakpoints(&self) -> Vec<u16> {
        self.breakpoints.iter().copied().collect()
    }

    // Save States
    #[wasm_bindgen]
    pub fn save_state(&self) -> Result<JsValue, JsValue> {
        // Implementation depends on your CPU struct's serializability
        // For now, return essential state
        let state = EmulatorState {
            registers: self.get_registers()?,
            memory_checksum: self.calculate_memory_checksum(),
            breakpoints: self.get_breakpoints(),
        };

        serde_wasm_bindgen::to_value(&state).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    #[wasm_bindgen]
    pub fn load_rom(&mut self, rom_data: &[u8]) -> Result<(), JsValue> {
        // Load ROM into memory
        for (i, &byte) in rom_data.iter().enumerate() {
            if i < 0x8000 {
                self.cpu.mmu.write(i as u16, byte);
            }
        }
        Ok(())
    }
}

// Helper implementations
impl GameBoyDebugger {
    fn decode_instruction(&self, address: u16, opcode: u8) -> DisassembledInstruction {
        // This would use your existing Opcode enum
        use crate::opcodes::Opcode;

        let decoded_opcode = Opcode::from_byte(opcode);
        let (mnemonic, operands, byte_length, cycles) = match decoded_opcode {
            Opcode::Nop => ("NOP".to_string(), "".to_string(), 1, 4),
            Opcode::LdBCNN => {
                let low = self.cpu.mmu.read(address + 1);
                let high = self.cpu.mmu.read(address + 2);
                let nn = ((high as u16) << 8) | (low as u16);
                ("LD".to_string(), format!("BC, ${:04X}", nn), 3, 12)
            },
            // ... implement for all opcodes
            _ => ("UNKNOWN".to_string(), "".to_string(), 1, 4),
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

    fn calculate_memory_checksum(&self) -> u32 {
        // Simple checksum for state validation
        let mut checksum = 0u32;
        for addr in 0x8000..0x9FFF {
            checksum = checksum.wrapping_add(self.cpu.mmu.read(addr) as u32);
        }
        checksum
    }
}

#[derive(Serialize, Deserialize)]
struct ExecutionResult {
    cycles: u64,
    hit_breakpoint: bool,
    pc_before: u16,
    pc_after: u16,
}

#[derive(Serialize, Deserialize)]
struct RunResult {
    total_cycles: u64,
    instructions_executed: u32,
    stopped_at_breakpoint: bool,
}

#[derive(Serialize, Deserialize)]
struct EmulatorState {
    registers: JsValue,
    memory_checksum: u32,
    breakpoints: Vec<u16>,
}
```

### Phase 2: React Frontend (Week 3-4)

#### 2.1 Project Setup

```bash
# Create React app with TypeScript
npx create-react-app macboy-debugger --template typescript
cd macboy-debugger

# Install additional dependencies
npm install --save-dev @types/node
npm install styled-components
npm install @types/styled-components
npm install react-virtualized-auto-sizer
npm install react-window

# Add Vite for better WASM support (optional)
npm install vite @vitejs/plugin-react vite-plugin-wasm vite-plugin-top-level-await
```

#### 2.2 TypeScript Definitions

```typescript
// src/types/emulator.ts
export interface RegisterState {
  a: number;
  b: number;
  c: number;
  d: number;
  e: number;
  h: number;
  l: number;
  pc: number;
  sp: number;
  flags: FlagState;
  ticks: number;
}

export interface FlagState {
  zero: boolean;
  negative: boolean;
  half_carry: boolean;
  carry: boolean;
}

export interface DisassembledInstruction {
  address: number;
  opcode: number;
  mnemonic: string;
  operands: string;
  bytes: number[];
  cycles: number;
}

export interface MemoryRegion {
  start_address: number;
  data: number[];
}

export interface EmulatorAPI {
  step(): Promise<any>;
  run_until_breakpoint(): Promise<any>;
  pause(): void;
  reset(): Promise<void>;
  get_registers(): Promise<RegisterState>;
  set_register(register: string, value: number): Promise<void>;
  get_memory(start: number, length: number): Promise<MemoryRegion>;
  set_memory(address: number, value: number): Promise<void>;
  disassemble(start: number, count: number): Promise<DisassembledInstruction[]>;
  add_breakpoint(address: number): boolean;
  remove_breakpoint(address: number): boolean;
  clear_breakpoints(): void;
  get_breakpoints(): number[];
  load_rom(data: Uint8Array): Promise<void>;
}
```

#### 2.3 Core Hook

```typescript
// src/hooks/useEmulator.ts
import { useCallback, useEffect, useRef, useState } from "react";
import { EmulatorAPI, RegisterState } from "../types/emulator";

let wasmModule: any = null;

export function useEmulator() {
  const [emulator, setEmulator] = useState<EmulatorAPI | null>(null);
  const [registers, setRegisters] = useState<RegisterState | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [isRunning, setIsRunning] = useState(false);

  useEffect(() => {
    const initWasm = async () => {
      try {
        if (!wasmModule) {
          // Dynamic import of WASM module
          wasmModule = await import("../wasm/macboy_bg.wasm");
          await wasmModule.default();
        }

        const { GameBoyDebugger } = wasmModule;
        const instance = new GameBoyDebugger();
        setEmulator(instance);

        // Initial register fetch
        const initialRegisters = await instance.get_registers();
        setRegisters(initialRegisters);

        setIsLoading(false);
      } catch (err) {
        setError(
          err instanceof Error ? err.message : "Failed to initialize emulator"
        );
        setIsLoading(false);
      }
    };

    initWasm();
  }, []);

  const step = useCallback(async () => {
    if (!emulator) return;

    try {
      const result = await emulator.step();
      const newRegisters = await emulator.get_registers();
      setRegisters(newRegisters);
      return result;
    } catch (err) {
      setError(err instanceof Error ? err.message : "Step execution failed");
    }
  }, [emulator]);

  const run = useCallback(async () => {
    if (!emulator) return;

    setIsRunning(true);
    try {
      const result = await emulator.run_until_breakpoint();
      const newRegisters = await emulator.get_registers();
      setRegisters(newRegisters);
      setIsRunning(false);
      return result;
    } catch (err) {
      setError(err instanceof Error ? err.message : "Run execution failed");
      setIsRunning(false);
    }
  }, [emulator]);

  const pause = useCallback(() => {
    if (!emulator) return;
    emulator.pause();
    setIsRunning(false);
  }, [emulator]);

  const reset = useCallback(async () => {
    if (!emulator) return;

    try {
      await emulator.reset();
      const newRegisters = await emulator.get_registers();
      setRegisters(newRegisters);
      setIsRunning(false);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Reset failed");
    }
  }, [emulator]);

  return {
    emulator,
    registers,
    isLoading,
    error,
    isRunning,
    step,
    run,
    pause,
    reset,
    clearError: () => setError(null),
  };
}
```

### Phase 3: UI Components (Week 5-6)

#### 3.1 Register Panel

```typescript
// src/components/RegisterPanel.tsx
import React from "react";
import styled from "styled-components";
import { RegisterState } from "../types/emulator";

const RegisterGrid = styled.div`
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 8px;
  padding: 16px;
  background: #f5f5f5;
  border-radius: 8px;
`;

const RegisterBox = styled.div`
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: 8px;
  background: white;
  border-radius: 4px;
  border: 1px solid #ddd;
`;

const RegisterLabel = styled.label`
  font-size: 12px;
  font-weight: bold;
  color: #666;
  margin-bottom: 4px;
`;

const RegisterValue = styled.input`
  font-family: "Courier New", monospace;
  font-size: 14px;
  text-align: center;
  border: none;
  background: transparent;
  width: 60px;

  &:focus {
    outline: 2px solid #007acc;
    border-radius: 2px;
  }
`;

const FlagsContainer = styled.div`
  display: flex;
  gap: 8px;
  margin-top: 16px;
`;

const FlagBox = styled.div<{ active: boolean }>`
  padding: 4px 8px;
  border-radius: 4px;
  font-size: 12px;
  font-weight: bold;
  background: ${(props) => (props.active ? "#ff6b6b" : "#e9ecef")};
  color: ${(props) => (props.active ? "white" : "#666")};
`;

interface RegisterPanelProps {
  registers: RegisterState;
  onRegisterChange: (register: string, value: number) => void;
}

export function RegisterPanel({
  registers,
  onRegisterChange,
}: RegisterPanelProps) {
  const handleInputChange = (
    register: string,
    event: React.ChangeEvent<HTMLInputElement>
  ) => {
    const value = parseInt(event.target.value, 16);
    if (!isNaN(value)) {
      onRegisterChange(register, value);
    }
  };

  const formatValue = (value: number, bytes: number = 1): string => {
    const hex = value.toString(16).toUpperCase();
    return hex.padStart(bytes * 2, "0");
  };

  return (
    <div>
      <h3>Registers</h3>
      <RegisterGrid>
        <RegisterBox>
          <RegisterLabel>A</RegisterLabel>
          <RegisterValue
            value={formatValue(registers.a)}
            onChange={(e) => handleInputChange("a", e)}
          />
        </RegisterBox>

        <RegisterBox>
          <RegisterLabel>B</RegisterLabel>
          <RegisterValue
            value={formatValue(registers.b)}
            onChange={(e) => handleInputChange("b", e)}
          />
        </RegisterBox>

        <RegisterBox>
          <RegisterLabel>C</RegisterLabel>
          <RegisterValue
            value={formatValue(registers.c)}
            onChange={(e) => handleInputChange("c", e)}
          />
        </RegisterBox>

        <RegisterBox>
          <RegisterLabel>D</RegisterLabel>
          <RegisterValue
            value={formatValue(registers.d)}
            onChange={(e) => handleInputChange("d", e)}
          />
        </RegisterBox>

        <RegisterBox>
          <RegisterLabel>E</RegisterLabel>
          <RegisterValue
            value={formatValue(registers.e)}
            onChange={(e) => handleInputChange("e", e)}
          />
        </RegisterBox>

        <RegisterBox>
          <RegisterLabel>H</RegisterLabel>
          <RegisterValue
            value={formatValue(registers.h)}
            onChange={(e) => handleInputChange("h", e)}
          />
        </RegisterBox>

        <RegisterBox>
          <RegisterLabel>L</RegisterLabel>
          <RegisterValue
            value={formatValue(registers.l)}
            onChange={(e) => handleInputChange("l", e)}
          />
        </RegisterBox>

        <RegisterBox>
          <RegisterLabel>PC</RegisterLabel>
          <RegisterValue
            value={formatValue(registers.pc, 2)}
            onChange={(e) => handleInputChange("pc", e)}
          />
        </RegisterBox>

        <RegisterBox>
          <RegisterLabel>SP</RegisterLabel>
          <RegisterValue
            value={formatValue(registers.sp, 2)}
            onChange={(e) => handleInputChange("sp", e)}
          />
        </RegisterBox>
      </RegisterGrid>

      <FlagsContainer>
        <FlagBox active={registers.flags.zero}>Z</FlagBox>
        <FlagBox active={registers.flags.negative}>N</FlagBox>
        <FlagBox active={registers.flags.half_carry}>H</FlagBox>
        <FlagBox active={registers.flags.carry}>C</FlagBox>
      </FlagsContainer>

      <div style={{ marginTop: "16px", fontSize: "12px", color: "#666" }}>
        Ticks: {registers.ticks.toLocaleString()}
      </div>
    </div>
  );
}
```

## 🚀 Build & Deployment

### Development Workflow

```bash
# Terminal 1: Build WASM on changes
cargo watch -x "build --target wasm32-unknown-unknown"

# Terminal 2: React development server
cd macboy-debugger && npm start

# Build script for continuous development
./scripts/dev-web.sh
```

### Production Build

```bash
# Optimized WASM build
wasm-pack build --target web --release --out-dir pkg

# Copy to React public directory
cp pkg/* macboy-debugger/public/wasm/

# React production build
cd macboy-debugger && npm run build

# Serve with proper WASM headers
npx serve -s build -p 3000
```

## 📊 Performance Considerations

### WASM Optimizations

- Use `wee_alloc` for smaller binary size
- Enable LTO in release builds
- Minimize string allocations
- Batch operations to reduce JS/WASM boundary crossings

### React Optimizations

- React.memo for expensive components
- Virtual scrolling for memory views
- Debounced updates for rapid changes
- Web Workers for heavy computations

### Memory Management

- Implement efficient memory diff algorithms
- Use typed arrays for memory transfers
- Clear unused state periodically
- Monitor memory usage in development

This specification provides a comprehensive roadmap for implementing the web-based debug terminal with modern best practices and performance considerations.
