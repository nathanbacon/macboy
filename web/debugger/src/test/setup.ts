import '@testing-library/jest-dom';
import { vi } from 'vitest';

// Hoist the mock to ensure it's available before any imports
const mockDebugger = vi.hoisted(() => ({
  new: vi.fn(() => mockDebugger),
  free: vi.fn(),
  load_rom: vi.fn(() => ({ success: true })),
  load_hex_string: vi.fn(() => 0x0100),
  load_custom_instructions: vi.fn(),
  load_test_program: vi.fn(),
  step: vi.fn(() => ({ 
    stopped: false, 
    pc: 0x0100, 
    instruction: 'NOP',
    cycles: 4 
  })),
  pause: vi.fn(),
  run_until_breakpoint: vi.fn(() => ({ 
    stopped: true, 
    reason: 'breakpoint',
    pc: 0x0100,
    cycles: 1000
  })),
  reset: vi.fn(() => ({ success: true })),
  get_registers: vi.fn(() => ({
    a: 0, f: 0, b: 0, c: 0, d: 0, e: 0, h: 0, l: 0,
    pc: 0x0100, sp: 0xFFFE, ime: false, cycles: 0,
    flags: { zero: false, negative: false, half_carry: false, carry: false },
    ticks: 0
  })),
  set_register: vi.fn(),
  get_memory: vi.fn((addr, len) => new Uint8Array(len)),
  set_memory: vi.fn(),
  disassemble: vi.fn((addr, count) => Array.from({ length: count }, (_, i) => ({
    address: addr + i,
    mnemonic: 'NOP',
    operands: '',
    bytes: [0x00],
    length: 1
  }))),
  get_current_instruction: vi.fn(() => ({
    address: 0x0100,
    mnemonic: 'NOP',
    operands: '',
    bytes: [0x00],
    length: 1
  })),
  add_breakpoint: vi.fn(() => true),
  remove_breakpoint: vi.fn(() => true),
  clear_breakpoints: vi.fn(),
  get_breakpoints: vi.fn(() => new Uint16Array([])),
}));

// Export for use in tests
export { mockDebugger };

// Mock the WASM initialization
vi.mock('../../../../pkg/macboy_wasm.js', () => ({
  default: vi.fn(() => Promise.resolve()),
  GameBoyDebugger: mockDebugger,
}));
