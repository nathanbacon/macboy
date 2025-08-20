# MacBoy Project Organization Guide

## 🎯 Current Status

Your project successfully compiles Rust to WebAssembly and has a working debug interface. Now it's time to organize the code for long-term maintainability and growth.

## 📋 Three Organizational Approaches

### Option 1: Keep Current Structure (Simple) ⭐

**Best for:** Quick prototyping, single developer, proof of concept

```
macboy/
├── src/                     # Current Rust code
│   ├── main.rs             # CLI entry point
│   ├── lib.rs              # WASM entry point
│   ├── debug_api.rs        # WASM debug interface
│   ├── cpu.rs, mmu.rs...   # Core emulator
│   └── utility/            # Helper modules
├── pkg/                    # Generated WASM (gitignored)
├── scripts/                # Build automation
├── test_wasm.html         # Current test interface
└── web-debugger/          # Future React app
    ├── package.json
    └── src/
```

**Pros:** Minimal changes, easy to understand
**Cons:** Will become messy as project grows

### Option 2: Workspace Structure (Recommended) 🚀

**Best for:** Professional development, multiple developers, long-term maintenance

```
macboy/
├── Cargo.toml             # Workspace root
├── crates/                # Rust workspace
│   ├── macboy-core/       # Pure emulator logic
│   ├── macboy-wasm/       # WebAssembly bindings
│   └── macboy-cli/        # CLI application
├── web/                   # Frontend applications
│   ├── debugger/          # React debug interface
│   └── playground/        # Simple test pages
├── scripts/               # Build & dev tools
├── docs/                  # Documentation
└── examples/              # Usage examples
```

**Pros:** Clean separation, scalable, professional
**Cons:** More initial setup work

### Option 3: Hybrid Approach (Balanced) ⚖️

**Best for:** Medium projects, gradual migration

```
macboy/
├── emulator/              # Core Rust code
├── wasm/                  # WebAssembly specific code
├── web-debugger/          # React application
├── scripts/               # Build tools
└── examples/              # Test interfaces
```

**Pros:** Good separation without complexity
**Cons:** Less flexible than full workspace

## 🛠️ Recommended Implementation Plan

### Phase 1: Improve Current Structure (Immediate)

1. **Organize existing code better:**

   ```bash
   # Run these commands in your project:
   mkdir -p web/playground
   mv test_wasm.html web/playground/index.html

   # Use the build scripts we created:
   ./scripts/build-wasm-dev.sh
   ./scripts/dev-server.sh
   ```

2. **Create proper React app:**
   ```bash
   # Create a professional React debugger
   npx create-react-app web-debugger --template typescript
   cd web-debugger
   npm install
   ```

### Phase 2: Add React Integration (Next 1-2 weeks)

1. **Set up WASM loading in React:**

   ```typescript
   // web-debugger/src/hooks/useEmulator.ts
   import { useEffect, useState } from 'react';
   import init, { GameBoyDebugger } from '../wasm/gb.js';

   export function useEmulator() {
     const [debugger, setDebugger] = useState<GameBoyDebugger | null>(null);
     const [isInitialized, setIsInitialized] = useState(false);

     useEffect(() => {
       async function initWasm() {
         await init();
         const db = new GameBoyDebugger();
         setDebugger(db);
         setIsInitialized(true);
       }
       initWasm();
     }, []);

     return { debugger, isInitialized };
   }
   ```

2. **Create React components:**
   ```bash
   # Component structure
   web-debugger/src/components/
   ├── DebugPanel.tsx          # Main container
   ├── RegisterView.tsx        # CPU registers
   ├── MemoryHexView.tsx      # Memory viewer
   ├── DisassemblyView.tsx    # Instruction disassembly
   ├── ControlPanel.tsx       # Step/run/pause controls
   └── BreakpointManager.tsx  # Breakpoint controls
   ```

### Phase 3: Advanced Features (Future)

- **State management** with React Context or Zustand
- **Virtual scrolling** for large memory views
- **Keyboard shortcuts** for debugging operations
- **Save/load states** functionality
- **Performance profiling** tools

## 🚀 Quick Start Guide

### For Immediate Development:

```bash
# 1. Build WASM
./scripts/build-wasm-dev.sh

# 2. Start development server
./scripts/dev-server.sh

# 3. Open http://localhost:8000/test_wasm.html
```

### For React Development:

```bash
# 1. Create React app
npx create-react-app web-debugger --template typescript

# 2. Install additional dependencies
cd web-debugger
npm install @types/node

# 3. Copy WASM files
cp ../pkg/* src/wasm/

# 4. Start React dev server
npm start
```

## 🏗️ Architecture Benefits

### Current Working Setup:

- ✅ Rust compiles to WebAssembly
- ✅ Debug API is functional
- ✅ Basic web interface works
- ✅ Build scripts are automated

### Next Steps Benefits:

- 🎯 **Professional UI** with React components
- 🔧 **Better Developer Experience** with hot reloading
- 📱 **Responsive Design** for different screen sizes
- ⚡ **Performance** with optimized React patterns
- 🧪 **Testing** capabilities for UI components

## 🤔 Decision Matrix

| Criteria          | Current Simple | Workspace | Hybrid |
| ----------------- | :------------: | :-------: | :----: |
| Setup Time        |     ⭐⭐⭐     |    ⭐     |  ⭐⭐  |
| Maintainability   |       ⭐       |  ⭐⭐⭐   |  ⭐⭐  |
| Scalability       |       ⭐       |  ⭐⭐⭐   |  ⭐⭐  |
| Professional Feel |      ⭐⭐      |  ⭐⭐⭐   |  ⭐⭐  |
| Learning Curve    |     ⭐⭐⭐     |    ⭐     |  ⭐⭐  |

## 💡 My Recommendation

**Start with improving your current structure** (Phase 1) since you have working WebAssembly. This gives you:

1. **Immediate progress** on the React interface
2. **Learning opportunity** with React + WASM integration
3. **Flexibility** to migrate to workspace later if needed
4. **Working demo** to show progress

**Then migrate to workspace structure** (Phase 2) once you're comfortable with the React integration.

Would you like me to help you implement any of these approaches?
