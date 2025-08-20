# MacBoy - GameBoy Emulator

[![CI](https://github.com/nathanbacon/macboy/actions/workflows/ci.yml/badge.svg)](https://github.com/nathanbacon/macboy/actions/workflows/ci.yml)

A GameBoy emulator written in Rust.

## Features

- CPU emulation with comprehensive instruction set support
- Memory management unit (MMU)
- Graphics processing unit (GPU) simulation
- Type-safe opcode enumeration (512 opcodes)
- Comprehensive test suite with coverage tracking
- **Detailed opcode test tracking** - See [OPCODE_TEST_COVERAGE.md](OPCODE_TEST_COVERAGE.md)
- **Web-based Debug Terminal** - Interactive debugging interface (see [Web Debug Terminal Plan](#web-debug-terminal-plan))

## Development

### Building

```bash
cargo build
```

### Running Tests

```bash
cargo test
```

### Coverage Reports

Generate coverage reports locally using the provided script:

```bash
./scripts/coverage.sh
```

Or manually:

```bash
# Install required tools
cargo install grcov
rustup component add llvm-tools-preview

# Generate coverage
RUSTFLAGS='-Cinstrument-coverage' LLVM_PROFILE_FILE='cargo-test-%p-%m.profraw' cargo test
grcov . --binary-path ./target/debug/deps/ -s . -t html --branch --ignore-not-existing --ignore '../*' --ignore "/*" -o coverage/html/
```

Open `coverage/html/index.html` in your browser to view the detailed coverage report.

### CI/CD

This project uses GitHub Actions for:

- **Continuous Integration**: Automated builds and testing on every push/PR
- **Coverage Tracking**: Generates coverage reports and uploads them as artifacts
- **Code Quality**: Linting with clippy and formatting checks with rustfmt
- **Dependency Updates**: Automated dependency updates via Dependabot

#### Viewing Coverage in GitHub

1. **PR Comments**: Coverage percentage is automatically commented on pull requests
2. **Artifacts**: Detailed HTML coverage reports are uploaded as build artifacts
3. **Download**: Go to Actions → Latest workflow run → Artifacts → Download "coverage-report"

#### Setting up External Coverage Services (Optional)

To integrate with external coverage services like Codecov:

1. Sign up for [Codecov](https://codecov.io) and connect your repository
2. Add your Codecov token as a repository secret named `CODECOV_TOKEN`
3. The workflow will automatically upload coverage data

## Coverage

Current coverage is tracked automatically in CI/CD. View coverage reports by:

1. **GitHub Actions Artifacts**: Download coverage reports from workflow runs
2. **PR Comments**: Coverage percentage shown automatically on pull requests
3. **Local Generation**: Use `./scripts/coverage.sh` to generate reports locally

## Project Structure

```
src/
├── main.rs                      # Entry point
├── cpu.rs                       # CPU implementation
├── opcodes.rs                   # Complete opcode enumeration
├── mmu.rs                       # Memory management
├── gpu.rs                       # Graphics processing
├── registers.rs                 # Register definitions
├── cartridge.rs                 # Cartridge/ROM handling
├── joypad.rs                   # Input handling
├── interrupts.rs               # Interrupt system
└── cpu_comprehensive_tests.rs  # Test suite
OPCODE_TEST_COVERAGE.md          # Detailed opcode test tracking
```

## Testing & Coverage

This project maintains comprehensive test coverage with detailed tracking:

- **CPU Instructions**: Systematic testing of all GameBoy CPU opcodes
- **Edge Cases**: Flag conditions, carry/borrow, overflow scenarios
- **Coverage Tracking**: See [OPCODE_TEST_COVERAGE.md](OPCODE_TEST_COVERAGE.md) for detailed status
- **CI Integration**: Automated coverage reporting on every commit

### Opcode Test Status

The GameBoy CPU has 256 primary opcodes + 256 extended (CB prefix) opcodes. Current coverage:

- **8-bit Loads**: ✅ 100% tested
- **8-bit Arithmetic**: ✅ ~70% tested
- **16-bit Operations**: ✅ 100% tested
- **Bit Operations**: ✅ 95% tested
- **Control Flow**: ❌ Major gaps (jumps, calls, returns)

For complete details, see [OPCODE_TEST_COVERAGE.md](OPCODE_TEST_COVERAGE.md).

## Architecture

The emulator follows a modular design:

- **Type-safe opcodes**: All 512 GameBoy CPU instructions are enumerated as Rust enums
- **Comprehensive testing**: Systematic testing of CPU instructions with edge cases
- **Coverage tracking**: Automated coverage analysis with detailed opcode-by-opcode tracking
- **Clean separation**: CPU, MMU, GPU, and other components are clearly separated

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests for new functionality (update [OPCODE_TEST_COVERAGE.md](OPCODE_TEST_COVERAGE.md) if adding opcode tests)
5. Ensure all tests pass and coverage is maintained
6. Submit a pull request

### Adding Opcode Tests

When adding tests for new opcodes:

1. Add your test to the appropriate test file (`cpu.rs` or `cpu_comprehensive_tests.rs`)
2. Update [OPCODE_TEST_COVERAGE.md](OPCODE_TEST_COVERAGE.md) to reflect the new test status
3. Include edge cases and flag condition testing
4. Follow existing test patterns for consistency

## License

This project is open source. Please see the LICENSE file for details.

---

## Web Debug Terminal Plan

### 🎯 Overview

Create a web-based debugging interface for the GameBoy emulator that provides real-time visualization of:

- CPU register states
- Memory contents (RAM, ROM, Video RAM)
- Disassembly view of upcoming instructions
- Step-by-step execution control
- Breakpoint management

### 🏗️ Architecture

```
┌─────────────────┐    ┌──────────────────┐    ┌─────────────────┐
│   React App     │◄──►│   WebAssembly    │◄──►│   Rust Core     │
│  (Debug UI)     │    │    (Bridge)      │    │   (Emulator)    │
└─────────────────┘    └──────────────────┘    └─────────────────┘
        │                       │                       │
        ▼                       ▼                       ▼
┌─────────────────┐    ┌──────────────────┐    ┌─────────────────┐
│  - Register UI  │    │  - wasm-bindgen  │    │  - CPU State    │
│  - Memory View  │    │  - JS Bindings   │    │  - MMU Access   │
│  - Disassembly  │    │  - Serialization │    │  - Debug API    │
│  - Controls     │    │  - Error Handling│    │  - Breakpoints  │
└─────────────────┘    └──────────────────┘    └─────────────────┘
```

### 📋 Implementation Plan

#### Phase 1: WebAssembly Foundation

1. **Add WebAssembly Dependencies**

   ```toml
   # Add to Cargo.toml
   [dependencies]
   wasm-bindgen = "0.2"
   js-sys = "0.3"
   web-sys = "0.3"
   serde = { version = "1.0", features = ["derive"] }
   serde-wasm-bindgen = "0.4"

   [lib]
   crate-type = ["cdylib"]
   ```

2. **Create Debug API Module** (`src/debug_api.rs`)

   ```rust
   use wasm_bindgen::prelude::*;

   #[wasm_bindgen]
   pub struct DebugEmulator {
       cpu: CPU<'static, MBC3>,
       breakpoints: Vec<u16>,
   }

   #[wasm_bindgen]
   impl DebugEmulator {
       #[wasm_bindgen(constructor)]
       pub fn new() -> DebugEmulator { /* ... */ }

       #[wasm_bindgen]
       pub fn step(&mut self) -> JsValue { /* Execute one instruction */ }

       #[wasm_bindgen]
       pub fn get_registers(&self) -> JsValue { /* Return register state */ }

       #[wasm_bindgen]
       pub fn get_memory(&self, start: u16, length: u16) -> Vec<u8> { /* ... */ }

       #[wasm_bindgen]
       pub fn disassemble(&self, address: u16, count: u8) -> JsValue { /* ... */ }
   }
   ```

3. **Register State Serialization**
   ```rust
   #[derive(Serialize)]
   pub struct RegisterState {
       pub a: u8, pub b: u8, pub c: u8, pub d: u8,
       pub e: u8, pub h: u8, pub l: u8,
       pub pc: u16, pub sp: u16,
       pub flags: FlagState,
   }
   ```

#### Phase 2: React Frontend Setup

1. **Initialize React Project**

   ```bash
   npx create-react-app macboy-debugger --template typescript
   cd macboy-debugger
   npm install --save-dev @types/node
   ```

2. **Add WebAssembly Support**

   ```bash
   npm install vite-plugin-wasm vite-plugin-top-level-await
   ```

3. **Project Structure**
   ```
   macboy-debugger/
   ├── src/
   │   ├── components/
   │   │   ├── RegisterPanel.tsx
   │   │   ├── MemoryView.tsx
   │   │   ├── DisassemblyView.tsx
   │   │   ├── ControlPanel.tsx
   │   │   └── BreakpointManager.tsx
   │   ├── hooks/
   │   │   ├── useEmulator.ts
   │   │   └── useDebugger.ts
   │   ├── types/
   │   │   └── emulator.ts
   │   └── utils/
   │       ├── formatters.ts
   │       └── opcodeUtils.ts
   └── wasm/
       └── macboy_bg.wasm
   ```

#### Phase 3: Core Components

1. **Register Panel** (`RegisterPanel.tsx`)

   ```typescript
   interface RegisterPanelProps {
     registers: RegisterState;
     onRegisterEdit: (reg: string, value: number) => void;
   }

   export function RegisterPanel({
     registers,
     onRegisterEdit,
   }: RegisterPanelProps) {
     return (
       <div className="register-panel">
         <div className="register-grid">
           <RegisterDisplay
             name="A"
             value={registers.a}
             onEdit={onRegisterEdit}
           />
           <RegisterDisplay
             name="B"
             value={registers.b}
             onEdit={onRegisterEdit}
           />
           {/* ... other registers */}
         </div>
         <FlagsDisplay flags={registers.flags} />
       </div>
     );
   }
   ```

2. **Memory View** (`MemoryView.tsx`)

   ```typescript
   interface MemoryViewProps {
     memory: Uint8Array;
     startAddress: number;
     highlightAddress?: number;
   }

   export function MemoryView({
     memory,
     startAddress,
     highlightAddress,
   }: MemoryViewProps) {
     return (
       <div className="memory-view">
         <div className="memory-header">
           <span>Address</span>
           <span>00 01 02 03 04 05 06 07 08 09 0A 0B 0C 0D 0E 0F</span>
           <span>ASCII</span>
         </div>
         {/* Render memory rows */}
       </div>
     );
   }
   ```

3. **Disassembly View** (`DisassemblyView.tsx`)

   ```typescript
   interface DisassemblyInstruction {
     address: number;
     opcode: number;
     mnemonic: string;
     operands: string;
     bytes: number[];
   }

   export function DisassemblyView({
     instructions,
     currentPC,
   }: DisassemblyViewProps) {
     return (
       <div className="disassembly-view">
         {instructions.map((instr) => (
           <DisassemblyLine
             key={instr.address}
             instruction={instr}
             isCurrent={instr.address === currentPC}
           />
         ))}
       </div>
     );
   }
   ```

#### Phase 4: Advanced Features

1. **Breakpoint System**

   ```rust
   // In Rust
   impl DebugEmulator {
       pub fn add_breakpoint(&mut self, address: u16) { /* ... */ }
       pub fn remove_breakpoint(&mut self, address: u16) { /* ... */ }
       pub fn run_until_breakpoint(&mut self) -> JsValue { /* ... */ }
   }
   ```

2. **Memory Editing**

   ```typescript
   const useMemoryEditor = () => {
     const editMemory = (address: number, value: number) => {
       emulator.set_memory(address, value);
       // Update UI
     };
     return { editMemory };
   };
   ```

3. **Save States**
   ```rust
   #[wasm_bindgen]
   impl DebugEmulator {
       pub fn save_state(&self) -> JsValue { /* Serialize entire state */ }
       pub fn load_state(&mut self, state: JsValue) { /* Restore state */ }
   }
   ```

### 🛠️ Technical Implementation Details

#### WebAssembly Compilation

```bash
# Build for web
wasm-pack build --target web --out-dir pkg

# Or for bundler
wasm-pack build --target bundler --out-dir pkg
```

#### Memory Management

- Use `wee_alloc` for smaller WASM binary size
- Implement efficient memory transfer between Rust and JS
- Consider shared memory for large memory dumps

#### Performance Optimizations

- Lazy loading of memory views (virtualized scrolling)
- Batch updates to reduce JS/WASM boundary crossings
- Efficient diff-based rendering for registers

#### Error Handling

```rust
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

macro_rules! console_log {
    ($($t:tt)*) => (log(&format_args!($($t)*).to_string()))
}
```

### 🔧 Build & Development Workflow

1. **Development Script** (`scripts/dev-web.sh`)

   ```bash
   #!/bin/bash
   # Build WASM
   wasm-pack build --target web --dev

   # Copy to React app
   cp pkg/* macboy-debugger/src/wasm/

   # Start React dev server
   cd macboy-debugger && npm start
   ```

2. **Production Build**

   ```bash
   # Optimized WASM build
   wasm-pack build --target web --release

   # React production build
   cd macboy-debugger && npm run build
   ```

### ❓ Technical Questions & Considerations

#### 1. Memory Access Patterns

**Question**: How should we handle large memory dumps efficiently?
**Options**:

- A) Stream memory in chunks (1KB pages)
- B) Full memory copy on demand
- C) Reactive updates only for changed regions

**Recommendation**: Option A for large views, Option C for small focused areas

#### 2. Instruction Disassembly

**Question**: Should disassembly happen in Rust or JavaScript?
**Options**:

- A) Rust: More efficient, type-safe, reuses existing opcode enums
- B) JavaScript: More flexible UI updates, easier formatting

**Recommendation**: Rust for accuracy, JS for presentation formatting

#### 3. Real-time Updates

**Question**: How to handle continuous execution mode?
**Options**:

- A) RequestAnimationFrame loop with configurable speed
- B) Web Workers for background execution
- C) WebAssembly threading (if supported)

**Recommendation**: Option A for simplicity, Option B for advanced features

#### 4. State Management

**Question**: How to manage emulator state in React?
**Options**:

- A) React Context + useReducer
- B) External state library (Zustand/Redux)
- C) Direct WASM instance management

**Recommendation**: Option A for simpler state, Option B for complex debugging features

#### 5. UI Responsiveness

**Question**: How to maintain 60fps while stepping through instructions?
**Considerations**:

- Debounce rapid updates
- Virtual scrolling for large lists
- Memoization of expensive computations
- Background processing of non-critical updates

### 📦 Deliverables

1. **WASM Package** (`macboy-core`)

   - Compiled emulator with debug API
   - TypeScript bindings
   - Documentation

2. **React Debug Interface** (`macboy-debugger`)

   - Complete debugging UI
   - Responsive design
   - Keyboard shortcuts
   - Export/import capabilities

3. **Integration Examples**
   - Embedding in existing web apps
   - Custom styling/theming
   - API usage examples

### 🚀 Future Enhancements

- **GPU State Visualization**: VRAM viewer, sprite inspector
- **Audio Debug**: Sound channel analysis
- **Performance Profiling**: Instruction timing, hotspot analysis
- **ROM Analysis**: Automatic symbol detection, jump table analysis
- **Collaborative Debugging**: Shared sessions, remote debugging

This plan provides a comprehensive roadmap for creating a professional-grade web-based GameBoy emulator debugger with modern technologies and best practices.
