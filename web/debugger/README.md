# MacBoy WASM Debugger

A browser-based Game Boy debugger built with React, TypeScript, and WebAssembly.

## Features

✅ **ROM Loading** - Load Game Boy ROM files (.gb, .gbc) with automatic MBC detection  
✅ **Custom Instructions** - Enter hex opcodes directly for testing  
✅ **Step Execution** - Execute instructions one at a time  
✅ **Continuous Running** - Run until breakpoint with pause capability  
✅ **Breakpoints** - Set/remove breakpoints at any address  
✅ **Register Panel** - View all CPU registers and flags in real-time  
✅ **Disassembly View** - See decoded instructions around current PC  
✅ **Memory Viewer** - Browse memory with hex dump and ASCII view  
✅ **Keyboard Shortcuts** - F10 (Step), F5 (Run)

## Quick Start

### 1. Build WASM Module

```bash
./scripts/build-wasm-dev.sh
```

### 2. Start Development Server

```bash
./scripts/dev-debugger.sh
```

Or manually:

```bash
cd web/debugger
npm install  # first time only
npm run dev
```

The debugger will open at `http://localhost:5173`

## Usage

### Loading a ROM

1. Click "Load ROM" button
2. Select a .gb or .gbc file
3. ROM info will display in header
4. PC automatically set to 0x0100

### Custom Instructions

1. Enter hex opcodes in bottom text area (e.g., `3E 42 06 10 80 00 76`)
2. Click "Load Instructions"
3. Code is loaded at 0x0100 and PC is set

### Debugging

- **Step (F10)**: Execute one instruction
- **Run (F5)**: Execute continuously until breakpoint
- **Pause**: Stop execution
- **Reset**: Reset CPU state

### Breakpoints

- Click any instruction in disassembly view to toggle breakpoint
- Or enter address in hex and click "Add" in Breakpoints panel
- Red dot (●) indicates active breakpoint

### Memory Browsing

- Enter hex address in Memory panel
- Click "Go" to navigate
- Displays 2KB at a time with virtualized scrolling

## Architecture

```
web/debugger/
├── src/
│   ├── types/emulator.ts          # TypeScript interfaces
│   ├── hooks/useEmulator.ts       # Main WASM integration hook
│   ├── components/                # React UI components
│   └── styles/global.css          # CSS variables & theme
├── public/wasm/                   # WASM files (auto-copied)
└── package.json
```

## WASM API

The `GameBoyDebugger` class exposes these methods:

| Method | Description |
|--------|-------------|
| `load_rom(data)` | Load ROM file, returns cartridge info |
| `load_hex_string(hex, addr?)` | Parse and load hex instructions |
| `step()` | Execute one instruction |
| `run_until_breakpoint(limit)` | Run with instruction limit |
| `get_registers()` | Read all CPU registers |
| `get_memory(addr, len)` | Read memory region |
| `disassemble(addr, count)` | Decode instructions |
| `add_breakpoint(addr)` | Add breakpoint |
| `remove_breakpoint(addr)` | Remove breakpoint |

## Development

### Building for Production

```bash
npm run build
```

Output goes to `dist/` directory.

### Project Structure

- **Rust WASM** ([crates/macboy-wasm/](../../crates/macboy-wasm/)) - Core debugger API
- **React Frontend** - This directory
- **Build Scripts** ([scripts/](../../scripts/)) - Automation

## Theming

Edit CSS variables in [src/styles/global.css](src/styles/global.css):

```css
:root {
  --bg-primary: #1a1b26;
  --bg-secondary: #24283b;
  --accent-primary: #7aa2f7;
  /* ... */
}
```

## Keyboard Shortcuts

- `F10` - Step one instruction
- `F5` - Run continuously
- `Enter` (in hex input) - Load instructions (with Ctrl)
- `Enter` (in address inputs) - Navigate

## Troubleshooting

### WASM not loading

Make sure you've built the WASM module:
```bash
./scripts/build-wasm-dev.sh
```

### Type errors

Regenerate type definitions:
```bash
cd web/debugger
npm run build
```

### Port already in use

Change port in `vite.config.ts`:
```typescript
export default defineConfig({
  server: { port: 3000 }
})
```
