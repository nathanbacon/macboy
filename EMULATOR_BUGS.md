# Known Emulator Bugs

This document tracks known bugs in the macboy GameBoy emulator that were discovered during comprehensive opcode testing.

## Fixed Bugs

### DEC rr - Wrong Register Pair (FIXED)
- **Location**: `crates/macboy-core/src/cpu.rs` line 1396
- **Issue**: The DEC macro for 16-bit register pairs wrote the result to hardcoded `b, c` registers instead of the specified register pair.
- **Impact**: DEC DE, DEC HL, and DEC SP all incorrectly modified BC instead of the target register.
- **Fix**: Changed `wide!(cpu.registers, b, c, res, cpu)` to `wide!(cpu.registers, $src_hi, $src_lo, res, cpu)`

---

## Open Bugs

### 1. SWAP (HL) - Writes Original Byte Instead of Result
- **Location**: `crates/macboy-core/src/cpu.rs` line 352
- **Issue**: The SWAP (HL) instruction calculates the swapped nibbles correctly into `res`, but then writes the original `byte` back to memory instead of `res`.
- **Code**:
  ```rust
  let res = (byte >> 4) | (byte << 4);
  // ... flag updates ...
  cpu.write_mem(address, byte);  // BUG: should be 'res'
  ```
- **Fix**: Change `cpu.write_mem(address, byte)` to `cpu.write_mem(address, res)`

### 2. CP/SUB Carry and Half-Carry Flags Inverted
- **Location**: `crates/macboy-core/src/cpu.rs` lines 1362-1363
- **Issue**: The CP and SUB instructions invert the carry and half-carry flags incorrectly.
- **Code**:
  ```rust
  cpu.registers.half_carry(!half_carry);
  cpu.registers.carry(!carry);
  ```
- **Explanation**: `overflowing_sub` returns `true` when a borrow occurs. The code inverts this, but on GameBoy:
  - Carry should be set when there IS a borrow (src > dest)
  - Half-carry should be set when there IS a borrow from bit 4
- **Fix**: Remove the `!` inversions:
  ```rust
  cpu.registers.half_carry(half_carry);
  cpu.registers.carry(carry);
  ```

### 3. JR C - Inverted Condition Logic
- **Location**: `crates/macboy-core/src/cpu.rs` (JR C, i8 macro)
- **Issue**: The JR C instruction jumps when carry is NOT set, but it should jump when carry IS set.
- **Code**:
  ```rust
  if carry {
      return;  // BUG: should jump when carry is set, not return
  }
  ```
- **Fix**: Invert the condition:
  ```rust
  if !carry {
      return;
  }
  ```

### 4. Timing Values Not Applied
- **Location**: `crates/macboy-core/src/cpu.rs` line 2087
- **Issue**: The `call()` function unconditionally adds 4 ticks regardless of the instruction. The timing values defined in `opcodes.rs` via `get_timing()` are never used.
- **Code**:
  ```rust
  pub fn call(&mut self, opcode: u8) {
      // ... execute instruction ...
      self.ticks += 4;  // Always adds 4, ignores actual timing
  }
  ```
- **Impact**: Instructions that should take 8, 12, 16, 20, or 24 cycles all only take 4.
- **Fix**: Use the timing from `Opcode::from(opcode).get_timing()` instead of hardcoded 4.

### 5. HRAM Not Implemented
- **Location**: `crates/macboy-core/src/mmu.rs` lines 87-89
- **Issue**: High RAM (0xFF80-0xFFFE) is not implemented and panics on access.
- **Code**:
  ```rust
  0xFF80..=0xFFFE => {
      panic!("unimplemented");
  }
  ```
- **Impact**: Any code using HRAM (commonly used for stack and fast variables) will crash.
- **Fix**: Add a 127-byte array for HRAM storage and implement read/write.

---

## Test Coverage

After fixing test issues, the opcode test suite shows:
- **50 tests passing**
- **3 tests ignored** (waiting for bug fixes above)

The ignored tests are:
1. `test_cp_register_variants` - blocked by CP/SUB flag inversion bug
2. `test_timing_accuracy` - blocked by timing not being applied
3. `test_io_operations` - blocked by HRAM not implemented

---

## Notes

Many test failures were due to test setup issues rather than emulator bugs:
- Tests writing to ROM addresses (0x0000-0x7FFF) which MBC3 ignores
- Tests using HRAM addresses (0xFF80-0xFFFE) for stack which panics
- Tests with incorrect flag logic expectations for conditional instructions
- Tests with wrong half-carry expectations (half-carry on ADD occurs when lower nibble overflows)
