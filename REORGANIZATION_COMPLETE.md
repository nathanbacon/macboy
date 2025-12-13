# MacBoy - Reorganized Project Structure

## 🎉 Project Successfully Reorganized!

Your MacBoy GameBoy emulator has been successfully reorganized into a professional workspace structure. Here's what changed and how to use the new structure.

## 📁 New Directory Structure

```
macboy/                           # Root workspace
├── Cargo.toml                    # Workspace configuration
├── Cargo.toml.backup            # Backup of original configuration
├── README.md
├── .gitignore
│
├── crates/                       # Rust workspace
│   ├── macboy-core/             # Core GameBoy emulator logic
│   │   ├── Cargo.toml           # Core dependencies (minimal)
│   │   └── src/
│   │       ├── lib.rs           # Library entry point
│   │       ├── cpu.rs           # CPU implementation
│   │       ├── mmu.rs           # Memory management
│   │       ├── gpu.rs           # Graphics processing
│   │       ├── cartridge.rs     # Cartridge handling
│   │       ├── opcodes.rs       # Instruction definitions
│   │       ├── registers.rs     # Register management
│   │       ├── interrupts.rs    # Interrupt handling
│   │       ├── joypad.rs        # Input handling
│   │       ├── gameboy.rs       # Main emulator struct
│   │       ├── sprite.rs        # Sprite handling
│   │       ├── run_loop.rs      # Execution loop
│   │       ├── port_mode_registers.rs # Port registers
│   │       ├── cpu_comprehensive_tests.rs # Core tests
│   │       ├── debug_test.rs    # Debug tests
│   │       ├── registers/       # Register definitions
│   │       │   └── gamepad_registers.rs
│   │       └── utility/         # Utility modules
│   │           ├── mod.rs
│   │           ├── convenience.rs
│   │           ├── file.rs
│   │           └── ui_state.rs
│   │
│   ├── macboy-wasm/             # WebAssembly bindings
│   │   ├── Cargo.toml           # WASM-specific dependencies
│   │   └── src/
│   │       ├── lib.rs           # WASM entry point
│   │       └── debug_api.rs     # WebAssembly debug interface
│   │
│   └── macboy-cli/              # Command-line interface
│       ├── Cargo.toml           # CLI dependencies
│       └── src/
│           └── main.rs          # CLI entry point
│
├── web/                         # Frontend applications
│   └── playground/              # Simple test interface
│       └── index.html           # Test WebAssembly interface
│
├── scripts/                     # Build & development tools
│   ├── build-wasm-dev.sh       # Development WASM build
│   ├── build-wasm-release.sh   # Production WASM build
│   ├── dev-server.sh           # Development server
│   └── coverage.sh             # Test coverage
│
├── pkg/                         # Generated WebAssembly artifacts
│   ├── macboy_wasm.js           # JavaScript bindings
│   ├── macboy_wasm_bg.wasm     # WebAssembly binary
│   ├── macboy_wasm.d.ts        # TypeScript definitions
│   └── package.json            # NPM package info
│
└── [Documentation files]       # Various .md files
```

## 🚀 How to Use the New Structure

### Building Individual Components

```bash
# Build the core emulator library
cargo build -p macboy-core

# Build the CLI application
cargo build -p macboy-cli

# Build the WebAssembly module
cargo build -p macboy-wasm

# Build everything
cargo build --workspace
```

### Running Tests

```bash
# Test core emulator
cargo test -p macboy-core

# Test all components
cargo test --workspace
```

### WebAssembly Development

```bash
# Quick development build
./scripts/build-wasm-dev.sh

# Start development server (builds WASM + starts HTTP server)
./scripts/dev-server.sh

# Production build
./scripts/build-wasm-release.sh
```

### Running the CLI

```bash
# Run the CLI emulator
cargo run -p macboy-cli

# Or build and run directly
cargo build -p macboy-cli
./target/debug/macboy
```

## 🎯 Benefits of the New Structure

### 1. **Clear Separation of Concerns**

- **macboy-core**: Pure emulator logic, no external dependencies
- **macboy-wasm**: WebAssembly-specific bindings and JavaScript interface
- **macboy-cli**: Command-line interface for desktop usage

### 2. **Independent Development**

- Each crate can be developed, tested, and deployed independently
- Core emulator can be used in different contexts (CLI, WASM, future GUI)
- WebAssembly interface doesn't affect core emulator performance

### 3. **Better Dependency Management**

- Core emulator has minimal dependencies (only serde)
- WebAssembly dependencies are isolated to the WASM crate
- CLI dependencies don't bloat the core library

### 4. **Professional Structure**

- Industry-standard workspace organization
- Easy to understand for new contributors
- Scalable for future features and frontends

### 5. **Build Efficiency**

- Only rebuild what changed
- Parallel compilation of independent crates
- Faster iteration during development

## 🛠️ Development Workflow

### Daily Development

```bash
# Start development environment
./scripts/dev-server.sh

# Edit code in crates/macboy-core/ or crates/macboy-wasm/
# Browser automatically refreshes when you rebuild

# Quick rebuild during development
./scripts/build-wasm-dev.sh
```

### Testing Changes

```bash
# Test core emulator changes
cargo test -p macboy-core

# Test WebAssembly interface
# Open http://localhost:8000/web/playground/ in browser
```

### Adding New Features

1. **Core Features**: Add to `crates/macboy-core/src/`
2. **WebAssembly Interface**: Expose in `crates/macboy-wasm/src/debug_api.rs`
3. **CLI Features**: Add to `crates/macboy-cli/src/main.rs`

## 🎉 What Works Right Now

✅ **Core Emulator**: All original functionality preserved  
✅ **WebAssembly Build**: Compiles successfully to WASM  
✅ **Debug Interface**: Full debug API exposed to JavaScript  
✅ **Test Interface**: Working HTML playground at `/web/playground/`  
✅ **Build Scripts**: Automated development and production builds  
✅ **CLI Interface**: Command-line emulator still works

## 🔄 Migration Notes

### What Was Moved

- Core emulator files: `src/*.rs` → `crates/macboy-core/src/`
- WebAssembly interface: `src/lib.rs` + `src/debug_api.rs` → `crates/macboy-wasm/src/`
- CLI interface: `src/main.rs` → `crates/macboy-cli/src/`
- Test interface: `test_wasm.html` → `web/playground/index.html`

### What Was Created

- Workspace `Cargo.toml` with shared dependencies
- Individual `Cargo.toml` files for each crate
- Updated build scripts for the new structure
- Import path updates to use `macboy-core` crate

### Backup Files

- `Cargo.toml.backup`: Original configuration preserved

## 🚀 Next Steps

### Immediate (Ready Now)

1. **Test the interface**: Visit http://localhost:8000/web/playground/
2. **Try core development**: Edit files in `crates/macboy-core/`
3. **Experiment with WASM**: Modify `crates/macboy-wasm/src/debug_api.rs`

### Short Term (Next 1-2 weeks)

1. **Create React App**: Professional debugging interface
2. **Add TypeScript Types**: Better developer experience
3. **Improve Build Process**: Watch mode, auto-reload

### Long Term (Future)

1. **Additional Frontends**: Desktop GUI, mobile apps
2. **Performance Optimization**: Core emulator improvements
3. **Advanced Debug Features**: Save states, reverse debugging

## 🤝 Contributing to the New Structure

The new structure makes it easier for multiple developers to work on different parts:

- **Emulator Core**: Work in `crates/macboy-core/`
- **Web Interface**: Work in `crates/macboy-wasm/` and `web/`
- **CLI Features**: Work in `crates/macboy-cli/`
- **Documentation**: Update relevant `.md` files

Each area can be developed independently without conflicts!

---

**🎮 Your GameBoy emulator is now organized like a professional Rust project!**
