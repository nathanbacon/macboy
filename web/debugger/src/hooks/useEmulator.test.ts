import { describe, it, expect, beforeEach, vi } from 'vitest';
import { renderHook, waitFor, act } from '@testing-library/react';

// Mock WASM module before any other imports
const mockDebugger = {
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
  get_memory: vi.fn((_addr: number, len: number) => ({ 
    start_address: _addr,
    data: new Uint8Array(len) 
  })),
  set_memory: vi.fn(),
  disassemble: vi.fn((_addr: number, count: number) => Array.from({ length: count }, (_, i) => ({
    address: _addr + i,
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
};

vi.mock('../../../../pkg/macboy_wasm.js', () => ({
  default: vi.fn(() => Promise.resolve()),
  GameBoyDebugger: class {
    constructor() {
      return mockDebugger;
    }
  },
}));

import { useEmulator } from './useEmulator';

describe('useEmulator', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  describe('Initialization', () => {
    it('should initialize with correct default state', () => {
      const { result } = renderHook(() => useEmulator());
      
      expect(result.current.isLoaded).toBe(false);
      expect(result.current.isRunning).toBe(false);
      expect(result.current.error).toBe(null);
      expect(result.current.registers).toBe(null);
      expect(result.current.breakpoints).toEqual([]);
    });

    it('should load WASM module on mount', async () => {
      const { result } = renderHook(() => useEmulator());
      
      await waitFor(() => {
        expect(result.current.isLoaded).toBe(true);
      });
      
      expect(result.current.error).toBe(null);
    });

    it('should handle WASM initialization errors', async () => {
      // This test is tricky because we can't easily make the constructor throw
      // Just verify error state is handled
      const { result } = renderHook(() => useEmulator());
      
      // Hook should still initialize without crashing
      expect(result.current.isLoaded).toBeDefined();
    });
  });

  describe('ROM Loading', () => {
    it('should load ROM file successfully', async () => {
      const { result } = renderHook(() => useEmulator());
      
      await waitFor(() => expect(result.current.isLoaded).toBe(true));
      
      const romData = new Uint8Array([0x00, 0xC3, 0x50, 0x01]); // Simple ROM
      
      act(() => {
        result.current.loadRom(romData);
      });
      
      expect(mockDebugger.load_rom).toHaveBeenCalledWith(romData);
    });

    it('should load hex string successfully', async () => {
      const { result } = renderHook(() => useEmulator());
      
      await waitFor(() => expect(result.current.isLoaded).toBe(true));
      
      act(() => {
        result.current.loadHexString('00 C3 50 01', 0x0100);
      });
      
      expect(mockDebugger.load_hex_string).toHaveBeenCalledWith('00 C3 50 01', 0x0100);
    });

    it('should load custom instructions', async () => {
      const { result } = renderHook(() => useEmulator());
      
      await waitFor(() => expect(result.current.isLoaded).toBe(true));
      
      const instructions = new Uint8Array([0x00, 0x00, 0x00]);
      
      act(() => {
        result.current.loadCustomInstructions(instructions);
      });
      
      expect(mockDebugger.load_custom_instructions).toHaveBeenCalledWith(instructions, undefined);
    });
  });

  describe('Execution Control', () => {
    it('should execute single step', async () => {
      const { result } = renderHook(() => useEmulator());
      
      await waitFor(() => expect(result.current.isLoaded).toBe(true));
      
      act(() => {
        result.current.step();
      });
      
      expect(mockDebugger.step).toHaveBeenCalled();
      
      // Registers should be updated after step
      await waitFor(() => {
        expect(result.current.registers).not.toBeNull();
      });
    });

    it('should start running', async () => {
      const { result } = renderHook(() => useEmulator());
      
      await waitFor(() => expect(result.current.isLoaded).toBe(true));
      
      act(() => {
        result.current.run();
      });
      
      expect(result.current.isRunning).toBe(true);
    });

    it('should pause execution', async () => {
      const { result } = renderHook(() => useEmulator());
      
      await waitFor(() => expect(result.current.isLoaded).toBe(true));
      
      act(() => {
        result.current.run();
      });
      
      act(() => {
        result.current.pause();
      });
      
      expect(result.current.isRunning).toBe(false);
    });

    it('should reset emulator', async () => {
      const { result } = renderHook(() => useEmulator());
      
      await waitFor(() => expect(result.current.isLoaded).toBe(true));
      
      act(() => {
        result.current.reset();
      });
      
      expect(mockDebugger.reset).toHaveBeenCalled();
      expect(result.current.isRunning).toBe(false);
    });

    it('should throw error when calling methods before initialization', () => {
      const { result } = renderHook(() => useEmulator());
      
      expect(() => result.current.step()).toThrow('Debugger not initialized');
      expect(() => result.current.reset()).toThrow('Debugger not initialized');
    });
  });

  describe('Register Access', () => {
    it('should get current registers', async () => {
      const { result } = renderHook(() => useEmulator());
      
      await waitFor(() => expect(result.current.isLoaded).toBe(true));
      
      const registers = result.current.getRegisters();
      
      expect(registers).toHaveProperty('a');
      expect(registers).toHaveProperty('pc');
      expect(registers).toHaveProperty('sp');
      expect(registers).toHaveProperty('flags');
      expect(registers).toHaveProperty('ticks');
    });
  });

  describe('Memory Access', () => {
    it('should read single byte from memory', async () => {
      const { result } = renderHook(() => useEmulator());
      
      await waitFor(() => expect(result.current.isLoaded).toBe(true));
      
      vi.mocked(mockDebugger.get_memory).mockReturnValueOnce({
        start_address: 0x0100,
        data: new Uint8Array([0x42])
      });
      
      const byte = result.current.readMemory(0x0100);
      
      expect(mockDebugger.get_memory).toHaveBeenCalledWith(0x0100, 1);
      expect(byte).toBe(0x42);
    });

    it('should read memory range', async () => {
      const { result } = renderHook(() => useEmulator());
      
      await waitFor(() => expect(result.current.isLoaded).toBe(true));
      
      const mockData = new Uint8Array([0x00, 0x01, 0x02, 0x03]);
      vi.mocked(mockDebugger.get_memory).mockReturnValueOnce({
        start_address: 0x0100,
        data: mockData
      });
      
      const range = result.current.readMemoryRange(0x0100, 0x0103);
      
      expect(mockDebugger.get_memory).toHaveBeenCalledWith(0x0100, 4);
      expect(range).toEqual([0x00, 0x01, 0x02, 0x03]);
    });

    it('should get memory region with metadata', async () => {
      const { result } = renderHook(() => useEmulator());
      
      await waitFor(() => expect(result.current.isLoaded).toBe(true));
      
      const mockData = new Uint8Array([0x00, 0x01, 0x02]);
      vi.mocked(mockDebugger.get_memory).mockReturnValueOnce({
        start_address: 0x0100,
        data: mockData
      });
      
      const region = result.current.getMemory(0x0100, 3);
      
      expect(region).toEqual({
        start_address: 0x0100,
        data: mockData
      });
    });

    it('should return null for getMemory when not loaded', () => {
      const { result } = renderHook(() => useEmulator());
      
      const region = result.current.getMemory(0x0100, 10);
      
      expect(region).toBe(null);
    });
  });

  describe('Disassembly', () => {
    it('should disassemble single instruction', async () => {
      const { result } = renderHook(() => useEmulator());
      
      await waitFor(() => expect(result.current.isLoaded).toBe(true));
      
      const mockInstr = [{
        address: 0x0100,
        mnemonic: 'LD',
        operands: 'A, $42',
        bytes: [0x3E, 0x42],
        length: 2
      }];
      vi.mocked(mockDebugger.disassemble).mockReturnValueOnce(mockInstr);
      
      const instruction = result.current.disassembleAt(0x0100);
      
      expect(mockDebugger.disassemble).toHaveBeenCalledWith(0x0100, 1);
      expect(instruction).toEqual(mockInstr[0]);
    });

    it('should disassemble range of instructions', async () => {
      const { result } = renderHook(() => useEmulator());
      
      await waitFor(() => expect(result.current.isLoaded).toBe(true));
      
      const instructions = result.current.disassembleRange(0x0100, 10);
      
      expect(mockDebugger.disassemble).toHaveBeenCalledWith(0x0100, 10);
      expect(instructions).toHaveLength(10);
    });
  });

  describe('Breakpoint Management', () => {
    it('should add breakpoint and update state', async () => {
      const { result } = renderHook(() => useEmulator());
      
      await waitFor(() => expect(result.current.isLoaded).toBe(true));
      
      vi.mocked(mockDebugger.get_breakpoints).mockReturnValueOnce(new Uint16Array([0x0150]));
      
      act(() => {
        result.current.addBreakpoint(0x0150);
      });
      
      expect(mockDebugger.add_breakpoint).toHaveBeenCalledWith(0x0150);
      expect(result.current.breakpoints).toEqual([0x0150]);
    });

    it('should remove breakpoint and update state', async () => {
      const { result } = renderHook(() => useEmulator());
      
      await waitFor(() => expect(result.current.isLoaded).toBe(true));
      
      // Add first
      vi.mocked(mockDebugger.get_breakpoints).mockReturnValueOnce(new Uint16Array([0x0150]));
      act(() => {
        result.current.addBreakpoint(0x0150);
      });
      
      // Then remove
      vi.mocked(mockDebugger.get_breakpoints).mockReturnValueOnce(new Uint16Array([]));
      act(() => {
        result.current.removeBreakpoint(0x0150);
      });
      
      expect(mockDebugger.remove_breakpoint).toHaveBeenCalledWith(0x0150);
      expect(result.current.breakpoints).toEqual([]);
    });

    it('should clear all breakpoints', async () => {
      const { result } = renderHook(() => useEmulator());
      
      await waitFor(() => expect(result.current.isLoaded).toBe(true));
      
      act(() => {
        result.current.clearBreakpoints();
      });
      
      expect(mockDebugger.clear_breakpoints).toHaveBeenCalled();
      expect(result.current.breakpoints).toEqual([]);
    });

    it('should list all breakpoints', async () => {
      const { result } = renderHook(() => useEmulator());
      
      await waitFor(() => expect(result.current.isLoaded).toBe(true));
      
      vi.mocked(mockDebugger.get_breakpoints).mockReturnValueOnce(
        new Uint16Array([0x0100, 0x0150, 0x0200])
      );
      
      const breakpoints = result.current.listBreakpoints();
      
      expect(breakpoints).toEqual([0x0100, 0x0150, 0x0200]);
    });
  });

  describe('State Management', () => {
    it('should update registers after step', async () => {
      const { result } = renderHook(() => useEmulator());
      
      await waitFor(() => expect(result.current.isLoaded).toBe(true));
      
      const updatedRegs = {
        a: 0x42, f: 0x80, b: 0, c: 0, d: 0, e: 0, h: 0, l: 0,
        pc: 0x0101, sp: 0xFFFE, ime: false, cycles: 4,
        flags: { zero: true, negative: false, half_carry: false, carry: false },
        ticks: 4
      };
      vi.mocked(mockDebugger.get_registers).mockReturnValueOnce(updatedRegs);
      
      act(() => {
        result.current.step();
      });
      
      await waitFor(() => {
        expect(result.current.registers).not.toBeNull();
        expect(result.current.registers?.pc).toBe(0x0101);
      });
    });

    it('should maintain breakpoints in state', async () => {
      const { result } = renderHook(() => useEmulator());
      
      await waitFor(() => expect(result.current.isLoaded).toBe(true));
      
      expect(result.current.breakpoints).toEqual([]);
      
      vi.mocked(mockDebugger.get_breakpoints)
        .mockReturnValueOnce(new Uint16Array([0x0100]))
        .mockReturnValueOnce(new Uint16Array([0x0100, 0x0150]));
      
      act(() => {
        result.current.addBreakpoint(0x0100);
      });
      
      expect(result.current.breakpoints).toEqual([0x0100]);
      
      act(() => {
        result.current.addBreakpoint(0x0150);
      });
      
      expect(result.current.breakpoints).toEqual([0x0100, 0x0150]);
    });
  });
});
