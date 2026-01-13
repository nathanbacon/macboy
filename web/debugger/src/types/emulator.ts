export interface RegisterState {
  a: number;
  b: number;
  c: number;
  d: number;
  e: number;
  h: number;
  l: number;
  pc: number;
  sp: number;
  flags: FlagState;
  ticks: number;
}

export interface FlagState {
  zero: boolean;
  negative: boolean;
  half_carry: boolean;
  carry: boolean;
}

export interface ExecutionResult {
  cycles: number;
  hit_breakpoint: boolean;
  pc_before: number;
  pc_after: number;
}

export interface RunResult {
  instructions_executed: number;
  cycles_elapsed: number;
  stop_reason: StopReason;
  final_pc: number;
}

export type StopReason = 
  | { Breakpoint: number }
  | 'CycleLimit'
  | 'Halt'
  | { IllegalOpcode: number };

export interface DisassembledInstruction {
  address: number;
  opcode: number;
  mnemonic: string;
  operands: string;
  bytes: number[];
  cycles: number;
}

export interface MemoryRegion {
  start_address: number;
  data: number[];
}

export interface CartridgeInfo {
  title: string;
  mbc_type: string;
  rom_size: number;
  ram_size: number;
  checksum_valid: boolean;
}

// WASM module interface
export interface GameBoyDebuggerWasm {
  load_rom(data: Uint8Array): CartridgeInfo;
  load_custom_instructions(bytes: Uint8Array, startAddress?: number): void;
  load_hex_string(hex: string, startAddress?: number): number;
  step(): ExecutionResult;
  run_until_breakpoint(maxInstructions: number): RunResult;
  pause(): void;
  reset(): void;
  get_registers(): RegisterState;
  set_register(register: string, value: number): void;
  get_memory(start: number, length: number): MemoryRegion;
  set_memory(address: number, value: number): void;
  disassemble(startAddress: number, count: number): DisassembledInstruction[];
  add_breakpoint(address: number): boolean;
  remove_breakpoint(address: number): boolean;
  clear_breakpoints(): void;
  get_breakpoints(): Uint16Array;
  get_current_instruction(): DisassembledInstruction;
}
