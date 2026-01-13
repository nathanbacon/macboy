import '@testing-library/jest-dom';
import { vi } from 'vitest';
import type { GameBoyDebuggerWasm } from '../types/emulator';

// Hoist the mock to ensure it's available before any imports
const mockDebugger = vi.hoisted((): Partial<GameBoyDebuggerWasm> => ({
  load_rom: vi.fn(() => ({ 
    title: 'Test ROM',
    mbc_type: 'ROM',
    rom_size: 32768,
    ram_size: 0,
    checksum_valid: true
  })),
  load_hex_string: vi.fn((): number => 0x0100),
  load_custom_instructions: vi.fn(),
  step: vi.fn(() => ({ 
    cycles: 4,
    hit_breakpoint: false, 
    pc_before: 0x0100, 
    pc_after: 0x0101
  })),
  pause: vi.fn(),
  run_until_breakpoint: vi.fn(() => ({ 
    instructions_executed: 1000,
    cycles_elapsed: 4000,
    stop_reason: 'CycleLimit' as const,
    final_pc: 0x0200
  })),
  reset: vi.fn(),
  get_registers: vi.fn(() => ({
    a: 0, f: 0, b: 0, c: 0, d: 0, e: 0, h: 0, l: 0,
    pc: 0x0100, sp: 0xFFFE, ime: false, cycles: 0,
    flags: { zero: false, negative: false, half_carry: false, carry: false },
    ticks: 0
  })),
  set_register: vi.fn(),
  get_memory: vi.fn((_addr: number, len: number) => ({
    start_address: _addr,
    data: Array(len).fill(0)
  })),
  set_memory: vi.fn(),
  disassemble: vi.fn((_addr: number, count: number) => Array.from({ length: count }, (_, i) => ({
    address: _addr + i,
    opcode: 0x00,
    mnemonic: 'NOP',
    operands: '',
    bytes: [0x00],
    cycles: 4
  }))),
  get_current_instruction: vi.fn(() => ({
    address: 0x0100,
    opcode: 0x00,
    mnemonic: 'NOP',
    operands: '',
    bytes: [0x00],
    cycles: 4
  })),
  add_breakpoint: vi.fn((): boolean => true),
  remove_breakpoint: vi.fn((): boolean => true),
  clear_breakpoints: vi.fn(),
  get_breakpoints: vi.fn((): Uint16Array => new Uint16Array([])),
}));

// Export for use in tests
export { mockDebugger };

// Mock the WASM initialization
vi.mock('../../../../pkg/macboy_wasm.js', () => ({
  default: vi.fn(() => Promise.resolve()),
  GameBoyDebugger: mockDebugger,
}));
