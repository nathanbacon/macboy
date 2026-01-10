import { test, expect } from '@playwright/test';

test.describe('WASM Memory Operations', () => {
  test('should read and write RAM correctly', async ({ page }) => {
    await page.goto('http://localhost:5173');
    
    const result = await page.evaluate(async () => {
      const wasm = await import('/wasm/macboy_wasm.js');
      await wasm.default();
      const gb = new wasm.GameBoyDebugger();
      
      // Write to RAM (0xC000 is start of work RAM)
      gb.set_memory(0xC000, 0x42);
      gb.set_memory(0xC001, 0x69);
      gb.set_memory(0xC002, 0xAB);
      
      // Read back
      const memory = gb.get_memory(0xC000, 4);
      
      return {
        startAddress: memory.start_address,
        data: Array.from(memory.data),
      };
    });
    
    expect(result.startAddress).toBe(0xC000);
    expect(result.data[0]).toBe(0x42);
    expect(result.data[1]).toBe(0x69);
    expect(result.data[2]).toBe(0xAB);
    expect(result.data[3]).toBe(0x00); // Unwritten byte should be 0
  });

  test('should execute LD (HL), A to store A in memory', async ({ page }) => {
    await page.goto('http://localhost:5173');
    
    const result = await page.evaluate(async () => {
      const wasm = await import('/wasm/macboy_wasm.js');
      await wasm.default();
      const gb = new wasm.GameBoyDebugger();
      
      // Load: LD A, $42; LD HL, $C000; LD (HL), A
      gb.load_hex_string('3E 42 21 00 C0 77', 0x0100);
      
      gb.step(); // LD A, $42
      gb.step(); // LD HL, $C000
      gb.step(); // LD (HL), A
      
      // Read memory at 0xC000
      const memory = gb.get_memory(0xC000, 1);
      const regs = gb.get_registers();
      
      return {
        memoryValue: memory.data[0],
        aValue: regs.a,
        hlValue: (regs.h << 8) | regs.l,
      };
    });
    
    expect(result.aValue).toBe(0x42);
    expect(result.hlValue).toBe(0xC000);
    expect(result.memoryValue).toBe(0x42); // A was stored at (HL)
  });

  test('should execute LD A, (HL) to load from memory', async ({ page }) => {
    await page.goto('http://localhost:5173');
    
    const result = await page.evaluate(async () => {
      const wasm = await import('/wasm/macboy_wasm.js');
      await wasm.default();
      const gb = new wasm.GameBoyDebugger();
      
      // Pre-fill memory
      gb.set_memory(0xC000, 0x99);
      
      // Load: LD HL, $C000; LD A, (HL)
      gb.load_hex_string('21 00 C0 7E', 0x0100);
      
      const regsBefore = gb.get_registers();
      
      gb.step(); // LD HL, $C000
      gb.step(); // LD A, (HL)
      
      const regsAfter = gb.get_registers();
      
      return {
        aBefore: regsBefore.a,
        aAfter: regsAfter.a,
      };
    });
    
    expect(result.aBefore).toBe(0x01); // Default value
    expect(result.aAfter).toBe(0x99); // Loaded from memory
  });

  test('should handle different memory regions', async ({ page }) => {
    await page.goto('http://localhost:5173');
    
    const result = await page.evaluate(async () => {
      const wasm = await import('/wasm/macboy_wasm.js');
      await wasm.default();
      const gb = new wasm.GameBoyDebugger();
      
      // Test different memory regions
      // ROM (already tested via load_hex_string)
      const rom = gb.get_memory(0x0100, 2);
      
      // RAM
      gb.set_memory(0xC000, 0xAA);
      const ram = gb.get_memory(0xC000, 1);
      
      // High RAM (HRAM)
      gb.set_memory(0xFF80, 0xBB);
      const hram = gb.get_memory(0xFF80, 1);
      
      return {
        romData: Array.from(rom.data),
        ramData: ram.data[0],
        hramData: hram.data[0],
      };
    });
    
    expect(result.ramData).toBe(0xAA);
    expect(result.hramData).toBe(0xBB);
  });
});
