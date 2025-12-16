# GameBoy Hardware Implementation Status

This document tracks the implementation status of GameBoy hardware components in the MacBoy emulator.

**Last Updated:** December 15, 2025

---

## Overview

The MacBoy emulator currently implements core CPU and memory management functionality, with varying levels of completeness for other hardware components. This document focuses on hardware subsystems (not CPU instruction coverage).

---

## ✅ Fully Implemented Components

### 1. CPU Core Structure
- **Status:** Implemented
- **Location:** `crates/macboy-core/src/cpu.rs`
- **Features:**
  - Opcode execution engine with function tables
  - Primary opcode table (256 opcodes)
  - Extended opcode table (CB prefix, 256 opcodes)
  - Tick counting for timing accuracy
  - Program counter management
  - Stack operations (push/pop)
  - Memory read/write interface
- **Notes:** CPU instruction implementation is separate from hardware implementation

### 2. Registers
- **Status:** Implemented
- **Location:** `crates/macboy-core/src/registers.rs`
- **Features:**
  - All 8-bit registers (A, B, C, D, E, H, L, F)
  - 16-bit register pairs (AF, BC, DE, HL)
  - Stack pointer (SP)
  - Program counter (PC)
  - Flag register with individual flag access

### 3. Memory Management Unit (MMU)
- **Status:** Core implemented, some features pending
- **Location:** `crates/macboy-core/src/mmu.rs`
- **Implemented Features:**
  - Full memory map (0x0000-0xFFFF)
  - ROM bank access (0x0000-0x7FFF)
  - VRAM access (0x8000-0x9FFF)
  - External RAM access (0xA000-0xBFFF)
  - Working RAM (0xC000-0xDFFF)
  - Internal RAM (0xFF80-0xFFFE)
  - Hardware registers (0xFF00-0xFF7F) with HardwareRegisters struct
  - Interrupt enable register (0xFFFF)
  - DMA transfer implementation (0xFF46)
- **Pending Features:**
  - Echo RAM (0xE000-0xFDFF) - currently panics
  - OAM direct access (0xFE00-0xFE9F) - currently panics
  - Prohibited area (0xFEA0-0xFEFF) - currently panics

### 4. Hardware Registers Structure
- **Status:** Implemented (storage only, no functional behavior)
- **Location:** `crates/macboy-core/src/mmu.rs` (HardwareRegisters struct)
- **Registers:**
  - P1 (0xFF00) - Joypad register
  - SB (0xFF01) - Serial transfer data
  - SC (0xFF02) - Serial transfer control
  - DIV (0xFF04) - Divider register
  - TIMA (0xFF05) - Timer counter
  - TMA (0xFF06) - Timer modulo
  - TAC (0xFF07) - Timer control
  - KEY1 (0xFF4D) - Speed switch (GBC)
  - VBK (0xFF4F) - VRAM bank (GBC)
  - RP (0xFF56) - Infrared port (GBC)
  - SVBK (0xFF70) - WRAM bank (GBC)
- **Notes:** Registers can be read/written but have no functional behavior yet

### 5. Cartridge/Memory Bank Controller (MBC)
- **Status:** Partially implemented
- **Location:** `crates/macboy-core/src/cartridge.rs`
- **Implemented:**
  - MBC3 implementation
  - ROM bank switching (banks 0x00-0x7F)
  - RAM bank switching (banks 0x00-0x03)
  - Read/write interface
- **Pending:**
  - MBC0 implementation (basic ROM only)
  - MBC1 implementation (started but incomplete)
  - RAM write protection
  - Real-time clock (RTC) counters for MBC3

### 6. Sprite/OAM System
- **Status:** Data structures implemented, rendering not implemented
- **Location:** `crates/macboy-core/src/sprite.rs`
- **Implemented Features:**
  - Sprite data structure (40 sprites)
  - Sprite flags (priority, flips, palette, bank)
  - Flag parsing from byte format
  - DMA transfer to OAM (in MMU)
- **Pending Features:**
  - Sprite rendering
  - Sprite-to-background priority
  - Sprite collision detection

### 7. Interrupts
- **Status:** Data structures implemented, handling not fully implemented
- **Location:** `crates/macboy-core/src/interrupts.rs`, `crates/macboy-core/src/cpu.rs`
- **Implemented:**
  - Interrupt enable/flag registers
  - Interrupt types: VBlank, LCD, Timer, Serial, Joypad
  - Interrupt enable/disable flags
  - IE register read/write (0xFFFF)
- **Pending:**
  - Actual interrupt handling/servicing
  - Interrupt priority
  - IF register (0xFF0F) - interrupt flags
  - HALT bug implementation

### 8. Input/Joypad
- **Status:** UI state tracking implemented, hardware register interface not implemented
- **Location:** `crates/macboy-core/src/utility/ui_state.rs`, `crates/macboy-core/src/joypad.rs`
- **Implemented:**
  - UIState struct for tracking button states
  - Button state: A, B, Start, Select, D-pad (up, down, left, right)
  - Negative edge detection (button press events)
  - Joypad interrupt request on input change
- **Pending:**
  - P1/JOYP register (0xFF00) implementation (currently in HardwareRegisters but non-functional)
  - Button matrix selection (action/direction)
  - Proper joypad register read/write

---

## 🟡 Partially Implemented Components

### 9. GPU/PPU (Picture Processing Unit)
- **Status:** Basic structure, minimal functionality
- **Location:** `crates/macboy-core/src/gpu.rs`
- **Implemented:**
  - VRAM structure (8KB video RAM)
  - OAM buffer (sprite attribute memory)
  - LCDC register structure (LCD control)
  - STAT register structure (LCD status)
  - Tick accumulation
  - Event generation (VBlank, LCD)
- **Pending:**
  - Actual rendering pipeline
  - Background rendering
  - Window rendering
  - Sprite rendering
  - Scanline processing
  - Mode timing (OAM search, pixel transfer, HBlank, VBlank)
  - LY/LYC comparison
  - Scroll registers (SCX, SCY)
  - Window position registers (WX, WY)
  - Palette registers (BGP, OBP0, OBP1)
  - LCDC getter (currently returns 0)

### 10. DMA (Direct Memory Access)
- **Status:** OAM DMA implemented, HDMA not implemented
- **Location:** `crates/macboy-core/src/mmu.rs`
- **Implemented:**
  - OAM DMA transfer (0xFF46)
  - Immediate transfer of 160 bytes to OAM
  - Source address calculation
- **Pending:**
  - Proper DMA timing (should take 160 machine cycles)
  - DMA memory access restrictions
  - HDMA (horizontal blank DMA) for GBC
  - GDMA (general DMA) for GBC

---

## ❌ Not Implemented Components

### 11. Timer
- **Status:** Not implemented (registers exist but non-functional)
- **Registers:** DIV (0xFF04), TIMA (0xFF05), TMA (0xFF06), TAC (0xFF07)
- **Required Implementation:**
  - DIV register (divider) - increments at 16384 Hz
  - TIMA register (timer counter) - configurable frequency
  - TMA register (timer modulo) - reload value for TIMA overflow
  - TAC register (timer control) - enable/disable and frequency select
  - Timer interrupt generation on TIMA overflow

### 12. Serial Communication
- **Status:** Not implemented (registers exist but non-functional)
- **Registers:** SB (0xFF01), SC (0xFF02)
- **Required Implementation:**
  - Serial data transfer
  - Internal/external clock selection
  - Serial interrupt generation
  - Link cable emulation (for multi-player)

### 13. Sound/APU (Audio Processing Unit)
- **Status:** Not implemented at all
- **Registers:** 0xFF10-0xFF26, 0xFF30-0xFF3F
- **Required Implementation:**
  - Channel 1: Square wave with sweep
  - Channel 2: Square wave
  - Channel 3: Custom waveform
  - Channel 4: Noise
  - Sound control registers
  - Master volume control
  - Sound panning
  - Wave pattern RAM

### 14. Boot ROM
- **Status:** Not implemented
- **Required Implementation:**
  - Boot sequence emulation
  - Nintendo logo display and scroll
  - Boot ROM disable register (0xFF50)
  - Initial register state setup

### 15. Game Boy Color (GBC) Features
- **Status:** Registers exist but non-functional
- **Partial Support:**
  - VRAM bank switching register (VBK - 0xFF4F)
  - WRAM bank switching register (SVBK - 0xFF70)
  - Speed switch register (KEY1 - 0xFF4D)
- **Required Implementation:**
  - Double speed mode
  - VRAM bank switching (bank 0/1)
  - WRAM bank switching (banks 1-7)
  - Color palettes (BCPS/BCPD, OCPS/OCPD)
  - HDMA/GDMA transfers
  - Infrared port (RP - 0xFF56)

---

## 📋 Summary Statistics

| Component Category | Status |
|-------------------|---------|
| CPU Core | ✅ Implemented |
| Memory Management | ✅ Core implemented, some areas pending |
| Registers (CPU) | ✅ Fully implemented |
| Registers (Hardware) | 🟡 Storage only, no behavior |
| Cartridge/MBC | 🟡 MBC3 partial, others missing |
| Sprites/OAM | 🟡 Data structures only |
| Interrupts | 🟡 Structure only, no handling |
| Input/Joypad | 🟡 Tracking only, no hardware interface |
| GPU/PPU | 🟡 Structure only, no rendering |
| DMA | 🟡 OAM DMA only |
| Timer | ❌ Not implemented |
| Serial | ❌ Not implemented |
| Sound/APU | ❌ Not implemented |
| Boot ROM | ❌ Not implemented |
| GBC Features | ❌ Not implemented |

---

## 🎯 Recommended Implementation Priority

Based on what's needed for basic game functionality:

### High Priority (Required for most games)
1. **GPU Rendering Pipeline** - Background, window, sprite rendering
2. **Timer System** - Many games rely on timer interrupts
3. **Interrupt Handling** - Proper interrupt servicing
4. **Joypad Register Interface** - P1/JOYP register implementation
5. **Complete MMU Memory Areas** - Echo RAM, OAM direct access

### Medium Priority (Enhanced compatibility)
6. **Boot ROM** - Proper initialization sequence
7. **Sound/APU** - Audio output
8. **Serial Communication** - Link cable support
9. **Additional MBC Types** - MBC0, MBC1, MBC5

### Low Priority (Advanced features)
10. **Game Boy Color Features** - Color palettes, banking, double speed
11. **HDMA/GDMA** - Advanced DMA modes
12. **Infrared Port** - Rare feature

---

## 📝 Notes

- **DMA Timing:** Current DMA implementation is instantaneous; real hardware takes 160 machine cycles
- **GPU Events:** GPU currently generates VBlank/LCD events but timing may not be accurate
- **Interrupt Servicing:** `request_interrupt()` exists but is mostly stubbed out
- **Empty Files:** `joypad.rs` and `port_mode_registers.rs` exist but are empty
- **Test Coverage:** Focus has been on CPU instruction testing, not hardware subsystem testing

---

## 🔗 Related Documentation

- [Opcode Test Coverage](OPCODE_TEST_COVERAGE.md) - CPU instruction test status
- [Screen Rendering Guide](SCREEN_RENDERING_GUIDE.md) - GPU implementation guide
- [WebAssembly Debug Spec](WEBASSEMBLY_DEBUG_SPEC.md) - Debug interface specification
- [Organization Guide](ORGANIZATION_GUIDE.md) - Project structure

---

*This document tracks hardware implementation status. For CPU opcode/instruction coverage, see OPCODE_TEST_COVERAGE.md*
