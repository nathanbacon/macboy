import { test, expect } from '@playwright/test';

test.describe('WASM 16-bit Operations', () => {
  test('should execute LD BC, nn correctly', async ({ page }) => {
    await page.goto('http://localhost:5173');
    
    const result = await page.evaluate(async () => {
      const wasm = await import('/wasm/macboy_wasm.js');
      await wasm.default();
      const gb = new wasm.GameBoyDebugger();
      
      // Load: LD BC, $1234
      gb.load_hex_string('01 34 12', 0x0100);
      
      gb.step();
      
      const regs = gb.get_registers();
      
      return {
        b: regs.b,
        c: regs.c,
        bc: (regs.b << 8) | regs.c,
      };
    });
    
    expect(result.bc).toBe(0x1234);
    expect(result.b).toBe(0x12);
    expect(result.c).toBe(0x34);
  });

  test('should execute LD DE, nn correctly', async ({ page }) => {
    await page.goto('http://localhost:5173');
    
    const result = await page.evaluate(async () => {
      const wasm = await import('/wasm/macboy_wasm.js');
      await wasm.default();
      const gb = new wasm.GameBoyDebugger();
      
      // Load: LD DE, $5678
      gb.load_hex_string('11 78 56', 0x0100);
      
      gb.step();
      
      const regs = gb.get_registers();
      
      return {
        d: regs.d,
        e: regs.e,
        de: (regs.d << 8) | regs.e,
      };
    });
    
    expect(result.de).toBe(0x5678);
    expect(result.d).toBe(0x56);
    expect(result.e).toBe(0x78);
  });

  test('should execute LD HL, nn correctly', async ({ page }) => {
    await page.goto('http://localhost:5173');
    
    const result = await page.evaluate(async () => {
      const wasm = await import('/wasm/macboy_wasm.js');
      await wasm.default();
      const gb = new wasm.GameBoyDebugger();
      
      // Load: LD HL, $ABCD
      gb.load_hex_string('21 CD AB', 0x0100);
      
      gb.step();
      
      const regs = gb.get_registers();
      
      return {
        h: regs.h,
        l: regs.l,
        hl: (regs.h << 8) | regs.l,
      };
    });
    
    expect(result.hl).toBe(0xABCD);
    expect(result.h).toBe(0xAB);
    expect(result.l).toBe(0xCD);
  });

  test('should execute INC BC correctly', async ({ page }) => {
    await page.goto('http://localhost:5173');
    
    const result = await page.evaluate(async () => {
      const wasm = await import('/wasm/macboy_wasm.js');
      await wasm.default();
      const gb = new wasm.GameBoyDebugger();
      
      // Load: LD BC, $00FF; INC BC
      gb.load_hex_string('01 FF 00 03', 0x0100);
      
      gb.step(); // LD BC, $00FF
      const regsBefore = gb.get_registers();
      
      gb.step(); // INC BC
      const regsAfter = gb.get_registers();
      
      return {
        bcBefore: (regsBefore.b << 8) | regsBefore.c,
        bcAfter: (regsAfter.b << 8) | regsAfter.c,
      };
    });
    
    expect(result.bcBefore).toBe(0x00FF);
    expect(result.bcAfter).toBe(0x0100); // Should wrap correctly
  });

  test('should execute DEC HL correctly', async ({ page }) => {
    await page.goto('http://localhost:5173');
    
    const result = await page.evaluate(async () => {
      const wasm = await import('/wasm/macboy_wasm.js');
      await wasm.default();
      const gb = new wasm.GameBoyDebugger();
      
      // Load: LD HL, $0100; DEC HL
      gb.load_hex_string('21 00 01 2B', 0x0100);
      
      gb.step(); // LD HL, $0100
      gb.step(); // DEC HL
      
      const regs = gb.get_registers();
      
      return {
        hl: (regs.h << 8) | regs.l,
      };
    });
    
    expect(result.hl).toBe(0x00FF);
  });

  test('should execute LD SP, nn correctly', async ({ page }) => {
    await page.goto('http://localhost:5173');
    
    const result = await page.evaluate(async () => {
      const wasm = await import('/wasm/macboy_wasm.js');
      await wasm.default();
      const gb = new wasm.GameBoyDebugger();
      
      // Load: LD SP, $FFFE
      gb.load_hex_string('31 FE FF', 0x0100);
      
      gb.step();
      
      const regs = gb.get_registers();
      
      return {
        sp: regs.sp,
      };
    });
    
    expect(result.sp).toBe(0xFFFE);
  });
});
