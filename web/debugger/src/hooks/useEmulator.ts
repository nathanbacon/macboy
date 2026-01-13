import { useState, useEffect, useCallback, useRef } from 'react';
import type { 
  GameBoyDebuggerWasm, 
  RegisterState, 
  MemoryRegion,
  DisassembledInstruction
} from '../types/emulator';

interface EmulatorState {
  emulator: GameBoyDebuggerWasm | null;
  isLoaded: boolean;
  isRunning: boolean;
  error: string | null;
  registers: RegisterState | null;
  breakpoints: number[];
}

export function useEmulator() {
  const [state, setState] = useState<EmulatorState>({
    emulator: null,
    isLoaded: false,
    isRunning: false,
    error: null,
    registers: null,
    breakpoints: [],
  });

  const runningRef = useRef(false);

  useEffect(() => {
    let mounted = true;

    async function initWasm() {
      try {
        console.log('Starting WASM initialization...');
        // Import directly from the pkg directory (Vite config allows this)
        const wasmModule = await import('../../../../pkg/macboy_wasm.js');
        console.log('WASM module imported:', wasmModule);
        
        // Initialize the WASM module
        await wasmModule.default();
        console.log('WASM module initialized');
        
        const emulator = new wasmModule.GameBoyDebugger();
        console.log('GameBoy debugger created:', emulator);

        if (mounted) {
          console.log('Setting state to loaded');
          setState({
            registers: null,
            breakpoints: [],
            emulator,
            isLoaded: true,
            isRunning: false,
            error: null,
          });
          console.log('State updated successfully');
        }
      } catch (err) {
        console.error('Failed to initialize WASM:', err);
        if (mounted) {
          setState(prev => ({
            ...prev,
            error: err instanceof Error ? err.message : 'Unknown error',
            isLoaded: false,
          }));
        }
      }
    }

    initWasm();

    return () => {
      mounted = false;
      runningRef.current = false;
    };
  }, []);

  const loadRom = useCallback((romData: Uint8Array) => {
    if (!state.emulator) {
      throw new Error('Debugger not initialized');
    }
    state.emulator.load_rom(romData);
  }, [state.emulator]);

  const loadHexString = useCallback((hexString: string, startAddress?: number) => {
    if (!state.emulator) {
      throw new Error('Debugger not initialized');
    }
    state.emulator.load_hex_string(hexString, startAddress);
  }, [state.emulator]);

  const loadCustomInstructions = useCallback((instructions: Uint8Array, startAddress?: number) => {
    if (!state.emulator) {
      throw new Error('Debugger not initialized');
    }
    state.emulator.load_custom_instructions(instructions, startAddress);
  }, [state.emulator]);

  const step = useCallback(() => {
    if (!state.emulator) {
      throw new Error('Debugger not initialized');
    }
    const result = state.emulator.step();
    // Update registers after stepping
    const registers = state.emulator.get_registers();
    setState(prev => ({ ...prev, registers }));
    return result;
  }, [state.emulator]);

  const run = useCallback(() => {
    if (!state.emulator) {
      throw new Error('Debugger not initialized');
    }
    
    setState(prev => ({ ...prev, isRunning: true }));
    runningRef.current = true;
    setState(prev => ({ ...prev, isRunning: true }));

    // Run in a loop, checking the running flag
    const runLoop = () => {
      if (!runningRef.current || !state.emulator) return;
      
      try {
        // Run a batch of instructions (1000 per frame for smooth execution)
        const result = state.emulator.run_until_breakpoint(1000);
        
        // Update registers after running
        const registers = state.emulator.get_registers();
        setState(prev => ({ ...prev, registers }));
        
        // Stop if we hit a breakpoint or other stop condition (not just cycle limit)
        if (typeof result.stop_reason === 'object' || result.stop_reason === 'Halt') {
          setState(prev => ({ ...prev, isRunning: false }));
          runningRef.current = false;
        } else if (runningRef.current) {
          requestAnimationFrame(runLoop);
        }
      } catch (err) {
        console.error('Runtime error:', err);
        setState(prev => ({ 
          ...prev, 
          isRunning: false,
          error: err instanceof Error ? err.message : 'Runtime error'
        }));
        runningRef.current = false;
      }
    };

    requestAnimationFrame(runLoop);
  }, [state.emulator]);

  const pause = useCallback(() => {
    runningRef.current = false;
    setState(prev => ({ ...prev, isRunning: false }));
  }, []);

  const reset = useCallback(() => {
    if (!state.emulator) {
      throw new Error('Debugger not initialized');
    }
    runningRef.current = false;
    state.emulator.reset();
    setState(prev => ({ ...prev, isRunning: false }));
  }, [state.emulator]);

  const getRegisters = useCallback((): RegisterState => {
    if (!state.emulator) {
      throw new Error('Debugger not initialized');
    }
    return state.emulator.get_registers();
  }, [state.emulator]);

  const readMemory = useCallback((address: number): number => {
    if (!state.emulator) {
      throw new Error('Debugger not initialized');
    }
    const memory = state.emulator.get_memory(address, 1);
    return memory.data[0];
  }, [state.emulator]);

  const readMemoryRange = useCallback((start: number, end: number): number[] => {
    if (!state.emulator) {
      throw new Error('Debugger not initialized');
    }
    const length = end - start + 1;
    const memory = state.emulator.get_memory(start, length);
    return Array.from(memory.data);
  }, [state.emulator]);

  const getMemory = useCallback((address: number, length: number): MemoryRegion | null => {
    if (!state.emulator) {
      return null;
    }
    const data = state.emulator.get_memory(address, length);
    return {
      start_address: address,
      data: data.data
    };
  }, [state.emulator]);

  const disassembleAt = useCallback((address: number): DisassembledInstruction => {
    if (!state.emulator) {
      throw new Error('Debugger not initialized');
    }
    const instructions = state.emulator.disassemble(address, 1);
    return instructions[0];
  }, [state.emulator]);

  const disassembleRange = useCallback((start: number, count: number): DisassembledInstruction[] => {
    if (!state.emulator) {
      throw new Error('Debugger not initialized');
    }
    return state.emulator.disassemble(start, count);
  }, [state.emulator]);

  const addBreakpoint = useCallback((address: number) => {
    if (!state.emulator) {
      throw new Error('Debugger not initialized');
    }
    state.emulator.add_breakpoint(address);
    const breakpoints = Array.from(state.emulator.get_breakpoints());
    setState(prev => ({ ...prev, breakpoints }));
  }, [state.emulator]);

  const removeBreakpoint = useCallback((address: number) => {
    if (!state.emulator) {
      throw new Error('Debugger not initialized');
    }
    state.emulator.remove_breakpoint(address);
    const breakpoints = Array.from(state.emulator.get_breakpoints());
    setState(prev => ({ ...prev, breakpoints }));
  }, [state.emulator]);

  const clearBreakpoints = useCallback(() => {
    if (!state.emulator) {
      throw new Error('Debugger not initialized');
    }
    state.emulator.clear_breakpoints();
    setState(prev => ({ ...prev, breakpoints: [] }));
  }, [state.emulator]);

  const listBreakpoints = useCallback((): number[] => {
    if (!state.emulator) {
      throw new Error('Debugger not initialized');
    }
    return Array.from(state.emulator.get_breakpoints());
  }, [state.emulator]);

  return {
    isLoaded: state.isLoaded,
    isRunning: state.isRunning,
    error: state.error,
    registers: state.registers,
    breakpoints: state.breakpoints,
    cartridgeInfo: null, // TODO: Add cartridge info support
    loadRom,
    loadHexString,
    loadCustomInstructions,
    loadHexInstructions: loadHexString, // Alias
    step,
    run,
    pause,
    reset,
    getRegisters,
    setRegister: () => {}, // TODO: Implement
    readMemory,
    readMemoryRange,
    getMemory,
    disassembleAt,
    disassembleRange,
    getDisassembly: disassembleRange, // Alias
    addBreakpoint,
    removeBreakpoint,
    clearBreakpoints,
    listBreakpoints,
  };
}
