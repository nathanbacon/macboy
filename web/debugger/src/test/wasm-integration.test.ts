import { describe, it, expect } from 'vitest';

// These tests require a browser environment with WASM support
// They are skipped in Node.js environment and should be run via Playwright e2e tests instead
describe.skip('WASM Integration Tests', () => {
  it('should load immediate instruction and execute it', async () => {
    // Dynamically import the real WASM module
    const wasm = await import('../../../../pkg/macboy_wasm.js');
    
    // Initialize WASM
    await wasm.default();
    
    // Create a new debugger instance
    const gbDebugger = new wasm.GameBoyDebugger();
    
    // Load "LD A, $42" instruction at 0x0100
    // Opcode: 0x3E (LD A, n), followed by immediate value 0x42
    gbDebugger.load_hex_string('3E 42', 0x0100);
    
    // Get initial register state
    const regsBefore = gbDebugger.get_registers();
    expect(regsBefore.a).toBe(0); // A register should be 0 initially
    
    // Execute the instruction
    const result = gbDebugger.step();
    
    // Verify execution result
    expect(result.pc_before).toBe(0x0100);
    expect(result.pc_after).toBe(0x0102); // LD A, n is 2 bytes
    expect(result.cycles).toBe(8); // LD A, n takes 8 cycles
    expect(result.mnemonic).toBe('LD');
    
    // Get register state after execution
    const regsAfter = gbDebugger.get_registers();
    expect(regsAfter.a).toBe(0x42); // A register should now contain 0x42
    expect(regsAfter.pc).toBe(0x0102); // PC should have advanced
  });

  it('should load and execute LD B, $10', async () => {
    const wasm = await import('../../../../pkg/macboy_wasm.js');
    await wasm.default();
    
    const gbDebugger = new wasm.GameBoyDebugger();
    
    // Load "LD B, $10" instruction
    // Opcode: 0x06, immediate: 0x10
    gbDebugger.load_hex_string('06 10', 0x0100);
    
    const regsBefore = gbDebugger.get_registers();
    expect(regsBefore.b).toBe(0);
    
    gbDebugger.step();
    
    const regsAfter = gbDebugger.get_registers();
    expect(regsAfter.b).toBe(0x10);
  });

  it('should execute multiple load instructions', async () => {
    const wasm = await import('../../../../pkg/macboy_wasm.js');
    await wasm.default();
    
    const gbDebugger = new wasm.GameBoyDebugger();
    
    // Load sequence: LD A,$42, LD B,$10, LD C,$20
    // Opcodes: 3E 42 06 10 0E 20
    gbDebugger.load_hex_string('3E 42 06 10 0E 20', 0x0100);
    
    // Execute first instruction (LD A,$42)
    gbDebugger.step();
    let regs = gbDebugger.get_registers();
    expect(regs.a).toBe(0x42);
    expect(regs.pc).toBe(0x0102);
    
    // Execute second instruction (LD B,$10)
    gbDebugger.step();
    regs = gbDebugger.get_registers();
    expect(regs.a).toBe(0x42); // A unchanged
    expect(regs.b).toBe(0x10); // B loaded
    expect(regs.pc).toBe(0x0104);
    
    // Execute third instruction (LD C,$20)
    gbDebugger.step();
    regs = gbDebugger.get_registers();
    expect(regs.a).toBe(0x42); // A unchanged
    expect(regs.b).toBe(0x10); // B unchanged
    expect(regs.c).toBe(0x20); // C loaded
    expect(regs.pc).toBe(0x0106);
  });
});


