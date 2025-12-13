# WebAssembly Debug Terminal - Quick Start Guide

## 🚀 Getting Started

### Prerequisites

- Rust (latest stable)
- Node.js 16+
- wasm-pack

### Installation

```bash
# Install wasm-pack
curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh

# Install dependencies
cargo install cargo-watch
```

## 📁 Project Structure

```
macboy/
├── src/
│   ├── debug_api.rs          # WebAssembly debug interface
│   ├── lib.rs                # WASM library entry point
│   └── [existing files...]
├── macboy-debugger/          # React debug UI
│   ├── src/
│   │   ├── components/       # UI components
│   │   ├── hooks/           # React hooks
│   │   ├── types/           # TypeScript definitions
│   │   └── wasm/            # WASM bindings
│   └── public/
└── scripts/
    ├── dev-web.sh           # Development workflow
    └── build-web.sh         # Production build
```

## 🛠️ Implementation Checklist

### Phase 1: WASM Foundation ✅

- [ ] Add WebAssembly dependencies to Cargo.toml
- [ ] Create debug_api.rs module
- [ ] Implement basic CPU state export
- [ ] Add memory inspection functions
- [ ] Create instruction disassembly
- [ ] Implement breakpoint system
- [ ] Add error handling and logging

### Phase 2: React Setup ✅

- [ ] Initialize React TypeScript project
- [ ] Configure WASM loading
- [ ] Create TypeScript interfaces
- [ ] Implement useEmulator hook
- [ ] Add error boundary components
- [ ] Setup development workflow

### Phase 3: UI Components ✅

- [ ] RegisterPanel component
- [ ] MemoryView component (with virtual scrolling)
- [ ] DisassemblyView component
- [ ] ControlPanel component
- [ ] BreakpointManager component
- [ ] StatusBar component

### Phase 4: Advanced Features ✅

- [ ] Save/load states
- [ ] Memory editing
- [ ] Keyboard shortcuts
- [ ] Export capabilities
- [ ] Performance profiling
- [ ] Mobile responsiveness

## 🔧 Key Commands

### Development

```bash
# Start development mode
./scripts/dev-web.sh

# Build WASM only
wasm-pack build --target web --dev

# Build React only
cd macboy-debugger && npm start

# Run tests
cargo test
npm test
```

### Production

```bash
# Full production build
./scripts/build-web.sh

# Deploy to static hosting
cd macboy-debugger && npm run build
```

## 🎯 Core Features

### Debug API Methods

```rust
// Execution control
step() -> ExecutionResult
run_until_breakpoint() -> RunResult
pause()
reset()

// State inspection
get_registers() -> RegisterState
set_register(name, value)
get_memory(start, length) -> MemoryRegion
set_memory(address, value)

// Disassembly
disassemble(start, count) -> DisassembledInstruction[]

// Breakpoints
add_breakpoint(address) -> bool
remove_breakpoint(address) -> bool
get_breakpoints() -> u16[]

// ROM loading
load_rom(data: &[u8])
```

### React Components

```typescript
// Main debug interface
<DebugInterface>
  <RegisterPanel registers={registers} onChange={handleRegisterChange} />
  <MemoryView memory={memory} highlight={pc} />
  <DisassemblyView instructions={instructions} currentPC={pc} />
  <ControlPanel onStep={step} onRun={run} onPause={pause} />
  <BreakpointManager breakpoints={breakpoints} onToggle={toggleBreakpoint} />
</DebugInterface>
```

## 📊 Performance Targets

### WASM Binary Size

- Development: < 500KB
- Production (optimized): < 200KB

### Runtime Performance

- Step execution: < 1ms
- Memory read (1KB): < 5ms
- Disassembly (20 instructions): < 2ms
- UI update after step: < 16ms (60fps)

### Memory Usage

- WASM heap: < 10MB
- React app: < 50MB
- Total browser memory: < 100MB

## 🐛 Common Issues & Solutions

### WASM Loading Errors

```javascript
// Ensure proper MIME type
// Add to server config or .htaccess:
AddType application/wasm .wasm
```

### React WASM Integration

```typescript
// Use dynamic imports for better error handling
const wasmModule = await import("../wasm/macboy_bg.wasm").catch((err) => {
  console.error("Failed to load WASM:", err);
  throw new Error("WebAssembly not supported or failed to load");
});
```

### Memory Access Patterns

```rust
// Batch memory operations for better performance
pub fn get_memory_batch(&self, addresses: &[u16]) -> Vec<u8> {
    addresses.iter().map(|&addr| self.cpu.mmu.read(addr)).collect()
}
```

## 🔍 Debugging Tips

### WASM Debugging

```rust
// Use console.log from Rust
console_log!("PC: {:04X}, Opcode: {:02X}", pc, opcode);

// Add performance timing
let start = web_sys::window().unwrap().performance().unwrap().now();
// ... operation ...
let end = web_sys::window().unwrap().performance().unwrap().now();
console_log!("Operation took {}ms", end - start);
```

### React Debugging

```typescript
// Add performance monitoring
const DebugPerformance = () => {
  useEffect(() => {
    const observer = new PerformanceObserver((list) => {
      console.log("Performance entries:", list.getEntries());
    });
    observer.observe({ entryTypes: ["measure"] });
  }, []);
};
```

## 🚀 Deployment Options

### Static Hosting

- GitHub Pages
- Netlify
- Vercel
- AWS S3 + CloudFront

### Container Deployment

```dockerfile
FROM nginx:alpine
COPY macboy-debugger/build /usr/share/nginx/html
COPY nginx.conf /etc/nginx/nginx.conf
EXPOSE 80
```

### Progressive Web App

```javascript
// Add to React app for offline capability
if ("serviceWorker" in navigator) {
  navigator.serviceWorker.register("/sw.js");
}
```

## 📚 Additional Resources

- [WebAssembly Documentation](https://webassembly.org/)
- [wasm-bindgen Guide](https://rustwasm.github.io/wasm-bindgen/)
- [React TypeScript Handbook](https://react-typescript-cheatsheet.netlify.app/)
- [GameBoy CPU Manual](https://gbdev.io/pandocs/)

## 🎉 Next Steps

1. Complete Phase 1 implementation
2. Set up continuous integration
3. Add comprehensive testing
4. Optimize for production
5. Add advanced debugging features
6. Create user documentation
7. Share with the emulation community!
