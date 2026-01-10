import { test, expect } from '@playwright/test';

test.describe('WASM Breakpoint Functionality', () => {
  test('should add and remove breakpoints', async ({ page }) => {
    await page.goto('http://localhost:5173');
    
    const result = await page.evaluate(async () => {
      const wasm = await import('/wasm/macboy_wasm.js');
      await wasm.default();
      const gb = new wasm.GameBoyDebugger();
      
      // Add breakpoints
      const added1 = gb.add_breakpoint(0x0100);
      const added2 = gb.add_breakpoint(0x0200);
      const addedDuplicate = gb.add_breakpoint(0x0100); // Should return false
      
      // Get all breakpoints
      const breakpoints = gb.get_breakpoints();
      
      // Remove one
      const removed = gb.remove_breakpoint(0x0100);
      const removedAgain = gb.remove_breakpoint(0x0100); // Should return false
      
      const breakpointsAfterRemove = gb.get_breakpoints();
      
      return {
        added1,
        added2,
        addedDuplicate,
        breakpoints: Array.from(breakpoints).sort(),
        removed,
        removedAgain,
        breakpointsAfterRemove: Array.from(breakpointsAfterRemove),
      };
    });
    
    expect(result.added1).toBe(true);
    expect(result.added2).toBe(true);
    expect(result.addedDuplicate).toBe(false);
    expect(result.breakpoints).toEqual([0x0100, 0x0200]);
    expect(result.removed).toBe(true);
    expect(result.removedAgain).toBe(false);
    expect(result.breakpointsAfterRemove).toEqual([0x0200]);
  });

  test('should clear all breakpoints', async ({ page }) => {
    await page.goto('http://localhost:5173');
    
    const result = await page.evaluate(async () => {
      const wasm = await import('/wasm/macboy_wasm.js');
      await wasm.default();
      const gb = new wasm.GameBoyDebugger();
      
      // Add multiple breakpoints
      gb.add_breakpoint(0x0100);
      gb.add_breakpoint(0x0200);
      gb.add_breakpoint(0x0300);
      
      const beforeClear = gb.get_breakpoints();
      
      gb.clear_breakpoints();
      
      const afterClear = gb.get_breakpoints();
      
      return {
        countBefore: beforeClear.length,
        countAfter: afterClear.length,
      };
    });
    
    expect(result.countBefore).toBe(3);
    expect(result.countAfter).toBe(0);
  });

  test('should stop at breakpoint during execution', async ({ page }) => {
    await page.goto('http://localhost:5173');
    
    const result = await page.evaluate(async () => {
      const wasm = await import('/wasm/macboy_wasm.js');
      await wasm.default();
      const gb = new wasm.GameBoyDebugger();
      
      // Load multiple NOP instructions
      gb.load_hex_string('00 00 00 00 00', 0x0100);
      
      // Set breakpoint at third instruction
      gb.add_breakpoint(0x0102);
      
      // Run until breakpoint (max 100 cycles)
      const runResult = gb.run_until_breakpoint(100);
      
      const regs = gb.get_registers();
      
      return {
        pc: regs.pc,
        finalPc: runResult.final_pc,
        stopReason: runResult.stop_reason,
        instructionsExecuted: runResult.instructions_executed,
      };
    });
    
    expect(result.pc).toBe(0x0102);
    expect(result.finalPc).toBe(0x0102);
    expect(result.stopReason).toEqual({ Breakpoint: { address: 0x0102 } });
    expect(result.instructionsExecuted).toBe(2); // Executed 2 NOPs before hitting breakpoint
  });

  test('should stop at cycle limit if no breakpoint hit', async ({ page }) => {
    await page.goto('http://localhost:5173');
    
    const result = await page.evaluate(async () => {
      const wasm = await import('/wasm/macboy_wasm.js');
      await wasm.default();
      const gb = new wasm.GameBoyDebugger();
      
      // Load infinite loop: JR -2 (0x18 0xFE)
      gb.load_hex_string('18 FE', 0x0100);
      
      // Run with cycle limit
      const runResult = gb.run_until_breakpoint(10);
      
      return {
        stopReason: runResult.stop_reason,
        instructionsExecuted: runResult.instructions_executed,
        cyclesElapsed: runResult.cycles_elapsed,
      };
    });
    
    expect(result.stopReason).toBe('CycleLimit');
    expect(result.instructionsExecuted).toBe(10);
    expect(result.cyclesElapsed).toBeGreaterThan(0);
  });
});
