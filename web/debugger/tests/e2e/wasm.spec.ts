import { test, expect } from '@playwright/test';

test.describe('WASM Integration Tests', () => {
  test('should load and execute LD A, $42', async ({ page }) => {
    // Navigate to the app root
    await page.goto('/');
    
    // Listen to console logs from the page
    page.on('console', msg => console.log('PAGE LOG:', msg.text()));
    
    // Execute WASM test in the browser context
    const result = await page.evaluate(async () => {
      // Import the WASM module (using the path that works in the app)
      const wasm = await import('../../../../pkg/macboy_wasm.js');
      await wasm.default();
      
      const gbDebugger = new wasm.GameBoyDebugger();
      console.log('Debugger created');
      
      // Load "LD A, $42" instruction at 0x0100
      // Opcode: 0x3E (LD A, n), immediate: 0x42
      const bytesLoaded = gbDebugger.load_hex_string('3E 42', 0x0100);
      console.log('Bytes loaded:', bytesLoaded);
      
      // Check what's at memory address 0x0100
      const memory = gbDebugger.get_memory(0x0100, 2);
      console.log('Memory at 0x0100:', memory.data);
      
      const regsBefore = gbDebugger.get_registers();
      console.log('Registers before:', regsBefore);
      
      const stepResult = gbDebugger.step();
      console.log('Step result:', stepResult);
      
      const regsAfter = gbDebugger.get_registers();
      console.log('Registers after:', regsAfter);
      
      return {
        bytesLoaded,
        memoryBytes: memory.data,
        initialA: regsBefore.a,
        finalA: regsAfter.a,
        pcBefore: stepResult.pc_before,
        pcAfter: stepResult.pc_after,
        cycles: stepResult.cycles,
      };
    });
    
    // Log the actual result for debugging
    console.log('Test result:', result);
    
    expect(result.bytesLoaded).toBe(2);
    expect(result.memoryBytes).toEqual([0x3E, 0x42]);
    // A register starts at 0x01 (boot value), but should become 0x42 after execution
    expect(result.initialA).toBe(0x01);
    expect(result.finalA).toBe(0x42);
    expect(result.pcBefore).toBe(0x0100);
    expect(result.pcAfter).toBe(0x0102); // LD A, n is 2 bytes
    expect(result.cycles).toBe(8); // LD A, n takes 8 cycles
  });

  test('should execute multiple load instructions', async ({ page }) => {
    await page.goto('/');
    
    const result = await page.evaluate(async () => {
      const wasm = await import('../../../../pkg/macboy_wasm.js');
      await wasm.default();
      
      const gbDebugger = new wasm.GameBoyDebugger();
      
      // Load: LD A,$42, LD B,$10, LD C,$20
      gbDebugger.load_hex_string('3E 42 06 10 0E 20', 0x0100);
      
      const step1 = gbDebugger.step();
      const step2 = gbDebugger.step();
      const step3 = gbDebugger.step();
      
      const regs = gbDebugger.get_registers();
      
      return {
        a: regs.a,
        b: regs.b,
        c: regs.c,
        pc: regs.pc,
        step1PC: step1.pc_after,
        step2PC: step2.pc_after,
        step3PC: step3.pc_after,
      };
    });
    
    console.log('Multi-step result:', result);
    
    expect(result.a).toBe(0x42);
    expect(result.b).toBe(0x10);
    expect(result.c).toBe(0x20);
    expect(result.pc).toBe(0x0106);
  });
});
