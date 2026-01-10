import { test, expect } from '@playwright/test';

test.describe('WASM Arithmetic Instructions', () => {
  test('should execute ADD A, n and set flags correctly', async ({ page }) => {
    await page.goto('http://localhost:5173');
    
    const result = await page.evaluate(async () => {
      const wasm = await import('/wasm/macboy_wasm.js');
      await wasm.default();
      const gb = new wasm.GameBoyDebugger();
      
      // Load: LD A, $FF; ADD A, $02
      // This should set carry flag (0xFF + 0x02 = 0x101, result 0x01)
      gb.load_hex_string('3E FF C6 02', 0x0100);
      
      gb.step(); // LD A, $FF
      const regsAfterLoad = gb.get_registers();
      
      gb.step(); // ADD A, $02
      const regsAfterAdd = gb.get_registers();
      
      return {
        aAfterLoad: regsAfterLoad.a,
        aAfterAdd: regsAfterAdd.a,
        carryFlag: regsAfterAdd.flags.carry,
        zeroFlag: regsAfterAdd.flags.zero,
        halfCarryFlag: regsAfterAdd.flags.half_carry,
      };
    });
    
    expect(result.aAfterLoad).toBe(0xFF);
    expect(result.aAfterAdd).toBe(0x01); // Wrapped around
    expect(result.carryFlag).toBe(true);
    expect(result.zeroFlag).toBe(false);
    expect(result.halfCarryFlag).toBe(true); // Half-carry from bit 3 to 4
  });

  test('should execute INC A and set zero flag', async ({ page }) => {
    await page.goto('http://localhost:5173');
    
    const result = await page.evaluate(async () => {
      const wasm = await import('/wasm/macboy_wasm.js');
      await wasm.default();
      const gb = new wasm.GameBoyDebugger();
      
      // Load: LD A, $FF; INC A
      gb.load_hex_string('3E FF 3C', 0x0100);
      
      gb.step(); // LD A, $FF
      gb.step(); // INC A (should wrap to 0x00 and set zero flag)
      
      const regs = gb.get_registers();
      
      return {
        a: regs.a,
        zeroFlag: regs.flags.zero,
        negativeFlag: regs.flags.negative,
      };
    });
    
    expect(result.a).toBe(0x00);
    expect(result.zeroFlag).toBe(true);
    expect(result.negativeFlag).toBe(false); // INC sets N to 0
  });

  test('should execute SUB A, n correctly', async ({ page }) => {
    await page.goto('http://localhost:5173');
    
    const result = await page.evaluate(async () => {
      const wasm = await import('/wasm/macboy_wasm.js');
      await wasm.default();
      const gb = new wasm.GameBoyDebugger();
      
      // Load: LD A, $10; SUB $05
      gb.load_hex_string('3E 10 D6 05', 0x0100);
      
      gb.step(); // LD A, $10
      gb.step(); // SUB $05
      
      const regs = gb.get_registers();
      
      return {
        a: regs.a,
        negativeFlag: regs.flags.negative,
        carryFlag: regs.flags.carry,
      };
    });
    
    expect(result.a).toBe(0x0B); // 0x10 - 0x05 = 0x0B
    expect(result.negativeFlag).toBe(true); // SUB always sets N
    expect(result.carryFlag).toBe(false); // No borrow needed
  });

  test('should execute DEC A and set negative flag', async ({ page }) => {
    await page.goto('http://localhost:5173');
    
    const result = await page.evaluate(async () => {
      const wasm = await import('/wasm/macboy_wasm.js');
      await wasm.default();
      const gb = new wasm.GameBoyDebugger();
      
      // Load: LD A, $01; DEC A
      gb.load_hex_string('3E 01 3D', 0x0100);
      
      gb.step(); // LD A, $01
      gb.step(); // DEC A
      
      const regs = gb.get_registers();
      
      return {
        a: regs.a,
        zeroFlag: regs.flags.zero,
        negativeFlag: regs.flags.negative,
      };
    });
    
    expect(result.a).toBe(0x00);
    expect(result.zeroFlag).toBe(true);
    expect(result.negativeFlag).toBe(true); // DEC sets N to 1
  });
});
