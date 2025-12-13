# Recommended Project Structure: Monorepo Approach

## 🏗️ Directory Structure

```
macboy/                           # Root project
├── Cargo.toml                    # Workspace configuration
├── README.md
├── .gitignore
├── scripts/                      # Build & development scripts
│   ├── build-wasm.sh            # WebAssembly build script
│   ├── dev.sh                   # Development server script
│   └── release.sh               # Production build script
│
├── crates/                       # Rust workspace
│   ├── macboy-core/             # Core GameBoy emulator
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── cpu.rs
│   │   │   ├── mmu.rs
│   │   │   ├── gpu.rs
│   │   │   └── ...              # Your existing emulator code
│   │   └── tests/
│   │
│   ├── macboy-wasm/             # WebAssembly bindings
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── debug_api.rs     # Your current debug_api.rs
│   │   │   └── utils.rs
│   │   └── pkg/                 # Generated WASM artifacts
│   │
│   └── macboy-cli/              # CLI binary (your current main.rs)
│       ├── Cargo.toml
│       └── src/
│           └── main.rs
│
├── web/                         # Frontend applications
│   ├── debugger/                # React debug interface
│   │   ├── package.json
│   │   ├── src/
│   │   │   ├── components/
│   │   │   │   ├── RegisterPanel.tsx
│   │   │   │   ├── MemoryView.tsx
│   │   │   │   ├── DisassemblyView.tsx
│   │   │   │   └── ControlPanel.tsx
│   │   │   ├── hooks/
│   │   │   │   ├── useEmulator.ts
│   │   │   │   └── useDebugger.ts
│   │   │   ├── types/
│   │   │   │   └── emulator.d.ts
│   │   │   ├── utils/
│   │   │   │   ├── formatters.ts
│   │   │   │   └── wasmLoader.ts
│   │   │   ├── App.tsx
│   │   │   └── index.tsx
│   │   ├── public/
│   │   └── dist/                # Built frontend
│   │
│   └── playground/              # Simple test interface (your current test_wasm.html)
│       ├── index.html
│       └── assets/
│
├── docs/                        # Documentation
│   ├── api/                     # API documentation
│   ├── architecture.md
│   └── development.md
│
└── examples/                    # Usage examples
    ├── simple-web/              # Basic HTML + JS example
    ├── react-integration/       # Advanced React example
    └── node-testing/            # Node.js testing example
```

## 📋 Implementation Steps

### Step 1: Create Workspace Structure

**Root Cargo.toml:**

```toml
[workspace]
members = [
    "crates/macboy-core",
    "crates/macboy-wasm",
    "crates/macboy-cli"
]

[workspace.dependencies]
# Shared dependencies
serde = { version = "1.0", features = ["derive"] }
```

### Step 2: Split Current Code

**crates/macboy-core/Cargo.toml:**

```toml
[package]
name = "macboy-core"
version = "0.1.0"
edition = "2021"

[dependencies]
serde = { workspace = true }
# Core emulator dependencies only
```

**crates/macboy-wasm/Cargo.toml:**

```toml
[package]
name = "macboy-wasm"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[dependencies]
macboy-core = { path = "../macboy-core" }
wasm-bindgen = "0.2"
js-sys = "0.3"
web-sys = { version = "0.3", features = ["console"] }
serde = { workspace = true }
serde-wasm-bindgen = "0.4"
console_error_panic_hook = "0.1"
wee_alloc = "0.4"
```

**crates/macboy-cli/Cargo.toml:**

```toml
[package]
name = "macboy-cli"
version = "0.1.0"
edition = "2021"

[[bin]]
name = "macboy"
path = "src/main.rs"

[dependencies]
macboy-core = { path = "../macboy-core" }
# CLI-specific dependencies
```

### Step 3: Create React App

```bash
# From project root
cd web
npx create-react-app debugger --template typescript
cd debugger

# Add dependencies
npm install --save-dev @types/node vite-plugin-wasm vite-plugin-top-level-await
```

### Step 4: Development Scripts

**scripts/build-wasm.sh:**

```bash
#!/bin/bash
set -e

echo "🔨 Building WebAssembly..."
cd crates/macboy-wasm
wasm-pack build --target web --out-dir ../../web/debugger/src/wasm

echo "✅ WebAssembly build complete"
```

**scripts/dev.sh:**

```bash
#!/bin/bash
set -e

echo "🚀 Starting development environment..."

# Build WASM in watch mode
./scripts/build-wasm.sh

# Start React dev server
cd web/debugger
npm start
```

## 🎯 Benefits of This Structure

1. **Clear Separation**: Core emulator logic separated from WebAssembly bindings and UI
2. **Reusability**: Core can be used for CLI, WASM, or other frontends
3. **Independent Development**: Frontend and backend can be developed separately
4. **Scalability**: Easy to add new frontends or bindings
5. **Testing**: Each component can be tested independently
6. **Deployment**: Different deployment strategies for different components

## 🔄 Alternative: Simpler Structure

If you prefer a simpler approach for now:

```
macboy/
├── src/                         # Keep current Rust structure
├── web-debugger/               # React app
│   ├── package.json
│   └── src/
└── pkg/                        # WASM output (gitignored)
```

This is easier to start with but less scalable long-term.

## 🚀 Migration Strategy

1. **Phase 1**: Move to workspace structure (crates/)
2. **Phase 2**: Create proper React app in web/debugger/
3. **Phase 3**: Add build scripts and automation
4. **Phase 4**: Add examples and documentation

Would you like me to help implement any of these structures?
